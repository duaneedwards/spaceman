use super::*;

impl Engine {
    pub(crate) const fn is_centered(&self) -> bool {
        self.centered_width.is_some()
    }

    pub(crate) fn set_centered_master(&mut self, width: Option<i32>) -> bool {
        if width == self.centered_width {
            return false;
        }
        self.centered_width = width;
        self.centered_minimums.clear();
        self.fit = None;
        self.sync_centered_order();
        self.invalidate();
        true
    }

    pub(crate) fn reorient_dwindle(&mut self, output: crate::Rect) -> bool {
        let mut layout = self.layout.clone();
        layout.reorient_dwindle(output);
        if layout == self.layout {
            return false;
        }
        self.commit_layout_tree(layout);
        true
    }

    pub(crate) fn centered_order(&self) -> &[Option<crate::SlotId>] {
        &self.centered_order.slots
    }

    pub(crate) fn restore_centered_order(&mut self, slots: Vec<Option<crate::SlotId>>) {
        self.centered_order.slots = slots;
        self.sync_centered_order();
    }

    pub(super) fn sync_centered_order(&mut self) {
        if self.is_centered() || !self.centered_order.slots.is_empty() {
            self.centered_order.sync(&self.model.workspace.slots);
        }
    }

    pub(super) fn centered_cells(
        &self,
        settings: &Settings,
        width: i32,
        visible: bool,
        onscreen_order: &[u32],
    ) -> Vec<(usize, Placement)> {
        let cells = self.centered_order.cells(
            settings.canvas(),
            width,
            settings.spacing.inner,
            &self.centered_minimums,
        );
        let mut projected: Vec<(usize, Placement)> = Vec::new();
        for (index, slot, cell) in cells {
            let Some(model_slot) = self.model.slot(slot) else {
                continue;
            };
            let frame = settings.spacing.tile(cell);
            let placement = Placement {
                slot,
                window: model_slot.bound_window().cloned(),
                frame,
            };
            if visible {
                if placement.window.is_none() {
                    continue;
                }
                if let Some(existing) = projected.iter_mut().find(|(_, other)| other.frame == frame)
                {
                    let rank = |placement: &Placement| {
                        let layer = placement
                            .window
                            .as_ref()
                            .and_then(|window| {
                                onscreen_order.iter().position(|id| *id == window.window_id)
                            })
                            .unwrap_or(usize::MAX);
                        let recency = self
                            .focus_order
                            .iter()
                            .position(|&slot| slot == placement.slot)
                            .unwrap_or(usize::MAX);
                        (layer, recency)
                    };
                    if rank(&placement) < rank(&existing.1) {
                        *existing = (index, placement);
                    }
                    continue;
                }
            }
            projected.push((index, placement));
        }
        projected
    }

    pub(crate) fn visible_placements(&self, settings: &Settings) -> Vec<Placement> {
        if let Some(width) = self.centered_width {
            return self
                .centered_cells(settings, width, true, &[])
                .into_iter()
                .map(|(_, placement)| placement)
                .collect();
        }
        self.placements(settings)
    }

    pub(crate) fn flip_fourth(&mut self) -> bool {
        let slots = &mut self.centered_order.slots;
        if self.centered_width.is_none()
            || !matches!(
                slots.as_slice(),
                [Some(_), Some(_), Some(_), Some(_)] | [Some(_), Some(_), Some(_), None, Some(_)]
            )
            || slots
                .iter()
                .flatten()
                .any(|id| self.model.slot(*id).and_then(Slot::bound_window).is_none())
        {
            return false;
        }
        if slots.len() == 4 {
            slots.insert(3, None);
        } else {
            slots.remove(3);
        }
        self.invalidate();
        true
    }

    pub(crate) fn swap_center(
        &mut self,
        index: usize,
        settings: &Settings,
        onscreen_order: &[u32],
    ) -> Option<PhysicalWindowId> {
        let width = self.centered_width?;
        if index == 0 {
            return None;
        }
        let center = self.centered_order.slots.first().copied().flatten()?;
        let (_, target) = self
            .centered_cells(settings, width, true, onscreen_order)
            .into_iter()
            .find(|(at, _)| *at == index)?;
        let target_window = target.window?;
        self.centered_order.swap(center, target.slot).then(|| {
            self.invalidate();
            target_window
        })
    }
}
