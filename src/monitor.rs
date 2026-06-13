use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Monitor {
    #[serde(default)]
    pub id: i64,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub make: String,
    #[serde(default)]
    pub model: String,
    #[serde(default)]
    pub serial: String,
    #[serde(default)]
    pub width: i32,
    #[serde(default)]
    pub height: i32,
    #[serde(rename = "refreshRate", default)]
    pub refresh_rate: f64,
    #[serde(default)]
    pub x: i32,
    #[serde(default)]
    pub y: i32,
    #[serde(default)]
    pub scale: f64,
    #[serde(default)]
    pub transform: i32,
    #[serde(default)]
    pub focused: bool,
    #[serde(default)]
    pub disabled: bool,
    #[serde(rename = "availableModes", default)]
    pub available_modes: Vec<String>,
    #[serde(rename = "mirrorOf", default)]
    pub mirror_of: String,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Mode {
    pub width: i32,
    pub height: i32,
    pub refresh: f64,
}

impl Monitor {
    pub fn matches(&self, query: &str) -> bool {
        self.name == query || self.stable_selector() == query || self.description.trim() == query
    }

    pub fn stable_selector(&self) -> String {
        let description = self.description_without_port();
        if description.is_empty() {
            self.name.clone()
        } else {
            format!("desc:{description}")
        }
    }

    pub fn effective_scale(&self) -> f64 {
        if self.scale > 0.0 {
            self.scale
        } else {
            1.0
        }
    }

    pub fn current_mode_string(&self) -> Option<String> {
        if self.width <= 0 || self.height <= 0 {
            return None;
        }

        let closest_available_mode = self
            .available_modes
            .iter()
            .filter_map(|mode| parse_mode(mode))
            .filter(|mode| mode.width == self.width && mode.height == self.height)
            .min_by(|left, right| {
                let left_delta = (left.refresh - self.refresh_rate).abs();
                let right_delta = (right.refresh - self.refresh_rate).abs();
                left_delta.total_cmp(&right_delta)
            });

        if let Some(mode) = closest_available_mode {
            if (mode.refresh - self.refresh_rate).abs() < 1.0 {
                return Some(mode.to_hyprland_mode());
            }
        }

        Some(format!(
            "{}x{}@{}",
            self.width,
            self.height,
            format_refresh(self.refresh_rate)
        ))
    }

    fn description_without_port(&self) -> String {
        let description = self.description.trim();
        let port_suffix = format!(" ({})", self.name);

        description
            .strip_suffix(&port_suffix)
            .unwrap_or(description)
            .trim()
            .to_string()
    }
}

impl Mode {
    pub fn to_hyprland_mode(self) -> String {
        format!(
            "{}x{}@{}",
            self.width,
            self.height,
            format_refresh(self.refresh)
        )
    }
}

pub fn parse_mode(raw: &str) -> Option<Mode> {
    let raw = raw.trim().strip_suffix("Hz").unwrap_or(raw.trim());
    let (resolution, refresh) = raw.split_once('@')?;
    let (width, height) = resolution.split_once('x')?;

    Some(Mode {
        width: width.parse().ok()?,
        height: height.parse().ok()?,
        refresh: refresh.parse().ok()?,
    })
}

pub fn format_refresh(refresh: f64) -> String {
    if !refresh.is_finite() {
        return "0".to_string();
    }

    let rounded = refresh.round();
    if (refresh - rounded).abs() < 0.01 {
        return format!("{rounded:.0}");
    }

    let mut formatted = format!("{refresh:.2}");
    while formatted.contains('.') && formatted.ends_with('0') {
        formatted.pop();
    }
    if formatted.ends_with('.') {
        formatted.pop();
    }
    formatted
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_available_mode_with_hz_suffix() {
        let mode = parse_mode("2560x1440@320.00Hz").unwrap();
        assert_eq!(mode.width, 2560);
        assert_eq!(mode.height, 1440);
        assert_eq!(mode.refresh, 320.0);
        assert_eq!(mode.to_hyprland_mode(), "2560x1440@320");
    }

    #[test]
    fn parses_hyprctl_monitor_json_shape() {
        let monitors: Vec<Monitor> = serde_json::from_str(
            r#"[
              {
                "id": 0,
                "name": "DP-1",
                "description": "Iiyama North America PL2791Q 0x01010101",
                "make": "Iiyama North America",
                "model": "PL2791Q",
                "serial": "0x01010101",
                "width": 2560,
                "height": 1440,
                "refreshRate": 319.99701,
                "x": 0,
                "y": 0,
                "scale": 1.0,
                "transform": 0,
                "focused": false,
                "disabled": false,
                "mirrorOf": "none",
                "availableModes": ["2560x1440@60.00Hz", "2560x1440@320.00Hz"]
              }
            ]"#,
        )
        .unwrap();

        assert_eq!(monitors[0].name, "DP-1");
        assert_eq!(
            monitors[0].stable_selector(),
            "desc:Iiyama North America PL2791Q 0x01010101"
        );
        assert_eq!(monitors[0].current_mode_string().unwrap(), "2560x1440@320");
    }
}
