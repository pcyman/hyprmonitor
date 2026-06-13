use anyhow::{bail, Context, Result};

use crate::{monitor::parse_mode, profile::MonitorRule};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    Left,
    Right,
    Above,
    Below,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Align {
    Start,
    Center,
    End,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Size {
    pub width: i32,
    pub height: i32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

impl Rect {
    pub fn from_rule(rule: &MonitorRule) -> Result<Self> {
        let size = Size::from_rule(rule)?;
        let position = rule
            .position
            .as_deref()
            .context("monitor rule is missing a position")?;
        let (x, y) = parse_position(position)?;

        Ok(Self {
            x,
            y,
            width: size.width,
            height: size.height,
        })
    }
}

impl Size {
    pub fn from_rule(rule: &MonitorRule) -> Result<Self> {
        if rule.disabled {
            bail!("disabled monitors do not have a layout size");
        }

        let mode = rule
            .mode
            .as_deref()
            .and_then(parse_mode)
            .context("monitor rule needs a numeric mode for layout calculation")?;
        let scale = rule
            .scale
            .as_deref()
            .unwrap_or("1")
            .parse::<f64>()
            .context("monitor rule needs a numeric scale for layout calculation")?;

        if scale <= 0.0 {
            bail!("scale must be greater than zero");
        }

        let mut width = (mode.width as f64 / scale).round() as i32;
        let mut height = (mode.height as f64 / scale).round() as i32;

        if swaps_axes(rule.transform.unwrap_or(0)) {
            std::mem::swap(&mut width, &mut height);
        }

        Ok(Self { width, height })
    }
}

pub fn place_relative(
    reference: Rect,
    target: Size,
    direction: Direction,
    align: Align,
) -> (i32, i32) {
    match direction {
        Direction::Right => {
            let x = reference.x + reference.width;
            let y = align_on_axis(reference.y, reference.height, target.height, align);
            (x, y)
        }
        Direction::Left => {
            let x = reference.x - target.width;
            let y = align_on_axis(reference.y, reference.height, target.height, align);
            (x, y)
        }
        Direction::Above => {
            let x = align_on_axis(reference.x, reference.width, target.width, align);
            let y = reference.y - target.height;
            (x, y)
        }
        Direction::Below => {
            let x = align_on_axis(reference.x, reference.width, target.width, align);
            let y = reference.y + reference.height;
            (x, y)
        }
    }
}

pub fn parse_position(position: &str) -> Result<(i32, i32)> {
    let (x, y) = position
        .split_once('x')
        .context("position must look like '<x>x<y>'")?;

    Ok((x.parse()?, y.parse()?))
}

fn align_on_axis(reference_start: i32, reference_size: i32, target_size: i32, align: Align) -> i32 {
    match align {
        Align::Start => reference_start,
        Align::Center => reference_start + ((reference_size - target_size) / 2),
        Align::End => reference_start + reference_size - target_size,
    }
}

fn swaps_axes(transform: i32) -> bool {
    matches!(transform, 1 | 3 | 5 | 7)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn places_monitor_to_the_right_with_alignment() {
        let reference = Rect {
            x: 0,
            y: 0,
            width: 2560,
            height: 1440,
        };
        let target = Size {
            width: 1920,
            height: 1080,
        };

        assert_eq!(
            place_relative(reference, target, Direction::Right, Align::Start),
            (2560, 0)
        );
        assert_eq!(
            place_relative(reference, target, Direction::Right, Align::Center),
            (2560, 180)
        );
    }
}
