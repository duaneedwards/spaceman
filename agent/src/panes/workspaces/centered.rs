use rune::{Drag, El, Phase, Tx, row, text};
use rune_kit::SegmentedControl;
use spaceman::{
    WorkspaceId,
    app::UiAction,
    centered_master::{DEFAULT_WIDTH, MAX_WIDTH, MIN_WIDTH},
};

use crate::{
    Ui,
    controls::{self, Paint},
    panes::layout::{preview, slider},
};

pub(super) fn rows(ui: &Ui, p: Paint, workspace: WorkspaceId, rows: &mut Vec<El>) {
    let width = ui.doc.centered_width(workspace);
    let picker = SegmentedControl::new(
        &["Default", "Centered Master"],
        Some(usize::from(width.is_some())),
    )
    .fit()
    .on_pick(move |ui: &mut Ui, index, _: &mut Tx| {
        let width = (index == 1).then(|| ui.doc.centered_width(workspace).unwrap_or(DEFAULT_WIDTH));
        save_width(ui, workspace, width);
    })
    .build(p.k)
    .key("layout");
    rows.push(controls::setting_row(
        p,
        &format!("workspace-{workspace}-layout"),
        "Layout",
        None,
        picker,
    ));
    if let Some(saved) = width {
        let width = ui
            .center_width_draft
            .filter(|(id, _)| *id == workspace)
            .map_or(saved, |(_, width)| width);
        rows.push(controls::setting_row(
            p,
            &format!("workspace-{workspace}-center-width"),
            "Center width",
            None,
            width_control(p, workspace, width),
        ));
        rows.push(
            controls::row_frame(&format!("workspace-{workspace}-center-preview"), false)
                .child(preview::centered(p, width)),
        );
    }
}

fn width_control(p: Paint, workspace: WorkspaceId, width: i32) -> El {
    let range = MAX_WIDTH - MIN_WIDTH;
    let bar = slider::bar(
        p,
        "width",
        "Center width",
        (width - MIN_WIDTH) as f32 / range as f32,
        move |ui: &mut Ui, drag: &mut Drag, tx: &mut Tx| {
            let width = MIN_WIDTH + slider::value_at(drag.start_x + drag.dx, drag.w, range);
            match drag.phase {
                Phase::Down | Phase::Move => {
                    tx.instant();
                    ui.center_width_draft = Some((workspace, width));
                }
                Phase::Up if drag.cancelled() => ui.center_width_draft = None,
                Phase::Up => save_width(ui, workspace, Some(width)),
            }
        },
        move |ui: &mut Ui, delta, _: &mut Tx| {
            if let Some(width) = ui.doc.centered_width(workspace) {
                save_width(
                    ui,
                    workspace,
                    Some((width + delta).clamp(MIN_WIDTH, MAX_WIDTH)),
                );
            }
        },
    );
    row()
        .key("center-width")
        .gap(12.0)
        .center_y()
        .child(bar)
        .child(
            text(format!("{width}%"))
                .font(p.tabular(p.meta()))
                .color(p.muted()),
        )
}

fn save_width(ui: &mut Ui, workspace: WorkspaceId, width: Option<i32>) {
    ui.center_width_draft = None;
    if ui.doc.centered_width(workspace) != width {
        ui.edit(|doc| doc.set_centered_width(workspace, width));
        if ui.error.is_none() {
            ui.send_action(UiAction::Retile);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rules::Doc;

    #[test]
    fn workspaces_keep_independent_widths_through_settings_edits() {
        let mut doc = Doc::parse("version = 1\n[settings]\nsingle_window_max_width = 1920\n");
        doc.set_centered_width(WorkspaceId::ONE, Some(50));
        doc.set_centered_width(WorkspaceId::TWO, Some(62));
        doc.set_centered_width(WorkspaceId::ONE, None);
        assert_eq!(doc.centered_width(WorkspaceId::ONE), None);
        assert_eq!(doc.centered_width(WorkspaceId::TWO), Some(62));
        assert_eq!(doc.spacing().single_window_max_width, 1920);
    }
}
