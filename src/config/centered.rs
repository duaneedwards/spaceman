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

impl Config {
    #[must_use]
    pub fn centered_width(&self, workspace: WorkspaceId) -> Option<i32> {
        self.centered_master
            .iter()
            .find_map(|&(id, width)| (id == workspace).then_some(width))
    }
}
