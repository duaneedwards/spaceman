//! The center column and alternating left/right satellite slots.

use std::collections::HashMap;

use crate::{Rect, Slot, SlotId};

pub const DEFAULT_WIDTH: i32 = 50;
pub const MIN_WIDTH: i32 = 30;
pub const MAX_WIDTH: i32 = 70;
const MIN_ROW_HEIGHT: i32 = 240;

#[derive(Clone, Debug, Default)]
pub(crate) struct Order {
    pub(crate) slots: Vec<Option<SlotId>>,
}

impl Order {
    pub(crate) fn sync(&mut self, slots: &[Slot]) {
        self.slots
            .iter_mut()
            .filter(|slot| slot.is_some_and(|id| !slots.iter().any(|slot| slot.id == id)))
            .for_each(|slot| *slot = None);
        if self.slots.first() == Some(&None) {
            // The model keeps surviving slots in arrival order, even after a swap.
            if let Some(index) = slots
                .iter()
                .find_map(|slot| self.slots.iter().position(|entry| *entry == Some(slot.id)))
            {
                self.slots.swap(0, index);
            }
        }
        for slot in slots {
            let entry = Some(slot.id);
            if self.slots.contains(&entry) {
                continue;
            }
            if let Some(vacancy) = self.slots.iter_mut().find(|entry| entry.is_none()) {
                *vacancy = entry;
            } else {
                self.slots.push(entry);
            }
        }
        self.slots.truncate(
            self.slots
                .iter()
                .rposition(Option::is_some)
                .map_or(0, |i| i + 1),
        );
    }

    pub(crate) fn swap(&mut self, first: SlotId, second: SlotId) -> bool {
        let index = |slot| self.slots.iter().position(|entry| *entry == Some(slot));
        if let (Some(a), Some(b)) = (index(first), index(second))
            && a != b
        {
            self.slots.swap(a, b);
            return true;
        }
        false
    }

    pub(crate) fn cells(
        &self,
        canvas: Rect,
        percent: i32,
        gap: i32,
        minimums: &HashMap<SlotId, (i32, i32)>,
    ) -> Vec<(usize, SlotId, Rect)> {
        let [left, middle, right] = columns(canvas, percent, gap);
        let mut cells = Vec::new();
        if let Some(Some(slot)) = self.slots.first() {
            cells.push((0, *slot, middle));
        }
        for (start, column) in [(1, left), (2, right)] {
            let side: Vec<_> = self
                .slots
                .iter()
                .copied()
                .enumerate()
                .skip(start)
                .step_by(2)
                .filter_map(|(index, slot)| Some((index, slot?)))
                .collect();
            if side.is_empty() {
                continue;
            }
            let min_height = side
                .iter()
                .filter_map(|(_, id)| minimums.get(id))
                .map(|&(_, height)| height)
                .max()
                .unwrap_or(0)
                .max(MIN_ROW_HEIGHT + gap);
            let rows = side.len().min((column.height / min_height).max(1) as usize);
            for (row, (index, slot)) in side.into_iter().enumerate() {
                let row = row.min(rows - 1) as i32;
                let y = column.height * row / rows as i32;
                let end = column.height * (row + 1) / rows as i32;
                cells.push((
                    index,
                    slot,
                    Rect {
                        y: column.y + y,
                        height: end - y,
                        ..column
                    },
                ));
            }
        }
        cells.sort_unstable_by_key(|&(index, _, _)| index);
        cells
    }
}

fn columns(canvas: Rect, percent: i32, gap: i32) -> [Rect; 3] {
    let center = ((canvas.width - gap).max(0) * percent / 100 + gap).min(canvas.width);
    let left = (canvas.width - center) / 2;
    [
        Rect {
            width: left,
            ..canvas
        },
        Rect {
            x: canvas.x + left,
            width: center,
            ..canvas
        },
        Rect {
            x: canvas.x + left + center,
            width: canvas.width - left - center,
            ..canvas
        },
    ]
}

/// Geometry for the center and first four side slots, shared with the Settings preview.
#[must_use]
pub fn preview(canvas: Rect, percent: i32) -> [Rect; 5] {
    let [left, center, right] = columns(canvas, percent, 0);
    let top = |side: Rect| Rect {
        height: side.height / 2,
        ..side
    };
    let bottom = |side: Rect| Rect {
        y: side.y + side.height / 2,
        height: side.height - side.height / 2,
        ..side
    };
    [center, top(left), top(right), bottom(left), bottom(right)]
}

pub(crate) fn parse_slot(raw: &str) -> Result<u8, String> {
    raw.parse::<u8>()
        .ok()
        .filter(|slot| (1..=10).contains(slot))
        .ok_or_else(|| format!("expected Centered Master side slot 1 through 10, got {raw:?}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        AppInstanceId, BindingState, Engine, PhysicalWindowId, Settings, WorkspaceId, Workspaces,
        config::Config,
    };

    const G9: Rect = Rect {
        x: 0,
        y: 0,
        width: 3840,
        height: 1050,
    };

    fn window(id: u32) -> PhysicalWindowId {
        PhysicalWindowId {
            app: AppInstanceId {
                pid: 1,
                launched_at: 1,
            },
            window_id: id,
        }
    }

    fn slot(id: u32) -> Slot {
        Slot {
            id: SlotId(u64::from(id)),
            binding: BindingState::Bound(window(id)),
        }
    }

    fn engine(count: u32) -> Engine {
        let mut engine = Engine::default();
        engine.set_centered_master(Some(DEFAULT_WIDTH));
        for id in 1..=count {
            engine.insert_slot(slot(id));
        }
        engine
    }

    #[test]
    fn center_and_sides_fill_in_order_without_using_the_empty_columns() {
        let settings = Settings::for_output(G9);
        let center = Rect {
            x: 960,
            y: 0,
            width: 1920,
            height: 1050,
        };
        let left = Rect {
            x: 0,
            y: 0,
            width: 960,
            height: 1050,
        };
        let right = Rect { x: 2880, ..left };
        for (count, expected) in [
            (1, vec![center]),
            (2, vec![center, left]),
            (3, vec![center, left, right]),
            (5, preview(G9, 50).to_vec()),
        ] {
            let frames: Vec<_> = engine(count)
                .placements(&settings)
                .into_iter()
                .map(|p| p.frame)
                .collect();
            assert_eq!(frames, expected);
        }
    }

    #[test]
    fn side_vacancies_are_reused_and_center_promotes_the_oldest_survivor() {
        let mut engine = engine(5);
        let settings = Settings::for_output(G9);
        assert_eq!(engine.swap_center(1, &settings, &[]), Some(window(2)));
        assert_eq!(engine.take_slot(&window(3)).unwrap().id, SlotId(3));
        assert_eq!(engine.swap_center(2, &settings, &[]), None);
        engine.insert_slot(slot(6));
        assert_eq!(engine.centered_order()[2], Some(SlotId(6)));
        assert_eq!(engine.take_slot(&window(2)).unwrap().id, SlotId(2));
        assert_eq!(engine.centered_order()[0], Some(SlotId(1)));
        assert_eq!(engine.centered_order()[1], None);
    }

    #[test]
    fn overflow_shares_the_last_cell_on_each_side_and_only_the_front_can_swap() {
        let mut engine = engine(9);
        let settings = Settings::for_output(Rect { height: 500, ..G9 });
        let placements = engine.placements(&settings);
        assert_eq!(placements[3].frame, placements[5].frame);
        assert_eq!(placements[4].frame, placements[6].frame);
        assert_eq!(engine.visible_placements(&settings).len(), 5);
        assert_eq!(engine.swap_center(5, &settings, &[]), None);
        engine.remember_insertion_focus(&window(6));
        assert_eq!(engine.swap_center(3, &settings, &[]), None);
        assert_eq!(engine.swap_center(5, &settings, &[4, 6, 8]), None);
        assert_eq!(engine.swap_center(5, &settings, &[]), Some(window(6)));
        assert_eq!(engine.centered_order()[0], Some(SlotId(6)));
    }

    #[test]
    fn changing_width_preserves_center_order_and_legacy_split_tree() {
        let mut engine = engine(3);
        let settings = Settings::for_output(G9);
        let tree = engine.layout().clone();
        assert_eq!(engine.swap_center(2, &settings, &[]), Some(window(3)));
        engine.set_centered_master(Some(60));
        assert_eq!(engine.placements(&settings)[0].frame.width, 2304);
        assert_eq!(engine.centered_order()[0], Some(SlotId(3)));
        engine.set_centered_master(None);
        assert_eq!(*engine.layout(), tree);
        assert_ne!(engine.placements(&settings)[0].frame.width, 2304);
    }

    #[test]
    fn explicit_layout_and_order_round_trip_separately() {
        let config = Config::parse("version = 1\n[centered_master]\n1 = 50\nA = 60\n").unwrap();
        let mut workspaces = Workspaces::default();
        config.configure_workspaces(&mut workspaces);
        let engine = workspaces.engine_mut(WorkspaceId::ONE);
        for id in 1..=4 {
            engine.insert_slot(slot(id));
        }
        engine.take_slot(&window(2)).unwrap();
        engine
            .swap_center(3, &Settings::for_output(G9), &[])
            .unwrap();
        let state = workspaces.state();
        state.validate().unwrap();
        let encoded = serde_json::to_string(&state).unwrap();
        // The standard config reads the optional workspace metadata and keeps its normal layout.
        let mut restored = Workspaces::default();
        restored.restore(serde_json::from_str(&encoded).unwrap());
        assert!(!restored.engine(WorkspaceId::ONE).is_centered());
        config.configure_workspaces(&mut restored);
        assert_eq!(restored.state(), state);
        assert!(
            restored
                .engine(WorkspaceId::named('A').unwrap())
                .is_centered()
        );
        assert!(!restored.engine(WorkspaceId::TWO).is_centered());
    }

    #[test]
    fn validation_catches_unusable_percentages_and_alias_workspace_keys() {
        for entry in ["1 = 29", "1 = 71", "11 = 50", "a = 50", "01 = 50"] {
            assert!(
                Config::parse(&format!("version = 1\n[centered_master]\n{entry}\n")).is_err(),
                "{entry}"
            );
        }
        assert!(
            Config::parse(
                "version = 1\n[shortcuts.bindings]\n\"ctrl+alt+shift+cmd+2\" = \"swap-center 2\"\n"
            )
            .is_ok()
        );
        assert!(parse_slot("0").is_err());
    }
}
