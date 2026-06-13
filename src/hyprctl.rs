use std::process::Command;

use anyhow::{bail, Context, Result};

use crate::monitor::Monitor;

pub fn monitors() -> Result<Vec<Monitor>> {
    let output = Command::new("hyprctl")
        .args(["-j", "monitors", "all"])
        .output()
        .context("failed to execute 'hyprctl -j monitors all'")?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        bail!("hyprctl failed: {}", stderr.trim());
    }

    serde_json::from_slice(&output.stdout).context("failed to parse hyprctl monitor JSON")
}
