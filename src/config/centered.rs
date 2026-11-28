use std::collections::BTreeMap;

use super::Config;
use crate::{
    WorkspaceId,
    centered_master::{MAX_WIDTH, MIN_WIDTH},
};

pub(super) fn parse_widths(
    widths: BTreeMap<String, i32>,
) -> Result<Vec<(WorkspaceId, i32)>, String> {
    let mut centered_master = Vec::new();
    for (key, width) in widths {
        let workspace = WorkspaceId::parse(&key)?;
        if workspace.to_string() != key || !(MIN_WIDTH..=MAX_WIDTH).contains(&width) {
            return Err(format!(
                "invalid Centered Master setting {key} = {width}; use a workspace ID and a width from {MIN_WIDTH} to {MAX_WIDTH}"
            ));
        }
        centered_master.push((workspace, width));
    }
    Ok(centered_master)
}

pub(super) fn parse_display(display: Option<String>) -> Result<Option<String>, String> {
    if display.as_ref().is_some_and(|id| id.trim().is_empty()) {
        return Err("centered_master_display must name a display ID".into());
    }
    Ok(display.map(|id| id.trim().to_owned()))
}

impl Config {
    #[must_use]
    pub fn centered_width(&self, workspace: WorkspaceId) -> Option<i32> {
        self.centered_master
            .iter()
            .find_map(|&(id, width)| (id == workspace).then_some(width))
    }

    #[must_use]
    pub const fn has_centered_display(&self) -> bool {
        self.centered_master_display.is_some()
    }

    pub(crate) fn centered_width_on(
        &self,
        workspace: WorkspaceId,
        display: Option<&str>,
    ) -> Option<i32> {
        if self
            .centered_master_display
            .as_deref()
            .is_some_and(|preferred| display.is_none_or(|id| !id.eq_ignore_ascii_case(preferred)))
        {
            return None;
        }
        self.centered_width(workspace)
    }
}
