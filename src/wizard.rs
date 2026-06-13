use std::io::{self, Write};

use anyhow::{bail, Context, Result};

use crate::{
    layout::{self, Align, Direction, Rect, Size},
    monitor::Monitor,
    profile::{MonitorRule, Profile},
};

pub struct WizardOutcome {
    pub profile_name: String,
    pub profile: Profile,
    pub apply: bool,
}

struct PlacedMonitor {
    name: String,
    selector: String,
    rect: Rect,
}

pub fn run(
    monitors: &[Monitor],
    suggested_profile_name: Option<&str>,
    force_apply: bool,
) -> Result<WizardOutcome> {
    let active_monitors: Vec<&Monitor> = monitors
        .iter()
        .filter(|monitor| !monitor.disabled)
        .collect();
    let disabled_monitors: Vec<&Monitor> =
        monitors.iter().filter(|monitor| monitor.disabled).collect();

    if active_monitors.is_empty() {
        bail!("hyprctl did not report any active monitors");
    }

    println!("Detected monitors:");
    for (index, monitor) in monitors.iter().enumerate() {
        let state = if monitor.disabled {
            "disabled"
        } else {
            "active"
        };
        let focused = if monitor.focused { ", focused" } else { "" };
        let mode = monitor
            .current_mode_string()
            .unwrap_or_else(|| "unknown mode".to_string());
        println!(
            "  {}. {} - {} ({state}{focused})",
            index + 1,
            monitor.name,
            mode
        );
        if !monitor.description.trim().is_empty() {
            println!("     {}", monitor.description.trim());
        }
    }

    let profile_name = match suggested_profile_name {
        Some(name) => name.to_string(),
        None => prompt_text("Profile name", Some("default"))?,
    };

    let default_primary = active_monitors
        .iter()
        .position(|monitor| monitor.focused)
        .unwrap_or(0);
    let primary_index = prompt_monitor("Primary monitor", &active_monitors, default_primary)?;
    let primary = active_monitors[primary_index];

    let mut primary_rule = MonitorRule::from_monitor(primary);
    primary_rule.position = Some("0x0".to_string());
    let primary_rect = Rect::from_rule(&primary_rule).with_context(|| {
        format!(
            "could not calculate layout size for primary monitor {}",
            primary.name
        )
    })?;

    let mut rules = vec![primary_rule.clone()];
    let mut placed = vec![PlacedMonitor {
        name: primary.name.clone(),
        selector: primary_rule.output.clone(),
        rect: primary_rect,
    }];

    for monitor in active_monitors {
        if monitor.name == primary.name {
            continue;
        }

        println!();
        println!("Configure {}:", monitor.name);
        let action = prompt_choice(
            "Action",
            &[
                Choice::new("place", "position relative to another monitor"),
                Choice::new("mirror", "mirror an already placed monitor"),
                Choice::new("disable", "turn this monitor off in the profile"),
            ],
            0,
        )?;

        match action {
            0 => {
                let reference_index = prompt_placed_monitor("Place relative to", &placed, 0)?;
                let direction = prompt_direction()?;
                let align = prompt_align(direction)?;
                let mut rule = MonitorRule::from_monitor(monitor);
                let target_size = Size::from_rule(&rule).with_context(|| {
                    format!(
                        "could not calculate layout size for monitor {}",
                        monitor.name
                    )
                })?;
                let reference = &placed[reference_index];
                let (x, y) = layout::place_relative(reference.rect, target_size, direction, align);
                rule.position = Some(format!("{x}x{y}"));
                let rect = Rect::from_rule(&rule)?;

                println!(
                    "  {} will be placed at {} relative to {}.",
                    monitor.name,
                    rule.position.as_deref().unwrap_or("unknown"),
                    reference.name
                );

                placed.push(PlacedMonitor {
                    name: monitor.name.clone(),
                    selector: rule.output.clone(),
                    rect,
                });
                rules.push(rule);
            }
            1 => {
                let reference_index = prompt_placed_monitor("Mirror", &placed, 0)?;
                let reference = &placed[reference_index];
                let mut rule = MonitorRule::from_monitor(monitor);
                rule.position = Some(format!("{}x{}", reference.rect.x, reference.rect.y));
                rule.mirror = Some(reference.name.clone());
                println!("  {} will mirror {}.", monitor.name, reference.name);
                rules.push(rule);
            }
            2 => {
                rules.push(MonitorRule {
                    output: monitor.name.clone(),
                    mode: None,
                    position: None,
                    scale: None,
                    disabled: true,
                    transform: None,
                    mirror: None,
                });
                println!("  {} will be disabled.", monitor.name);
            }
            _ => unreachable!(),
        }
    }

    if !disabled_monitors.is_empty()
        && prompt_yes_no(
            "Keep currently disabled monitors disabled in this profile",
            true,
        )?
    {
        for monitor in disabled_monitors {
            rules.push(MonitorRule {
                output: monitor.name.clone(),
                mode: None,
                position: None,
                scale: None,
                disabled: true,
                transform: None,
                mirror: None,
            });
        }
    }

    let apply = if force_apply {
        true
    } else {
        prompt_yes_no("Write this profile to monitors.lua now", false)?
    };

    Ok(WizardOutcome {
        profile_name,
        profile: Profile { monitors: rules },
        apply,
    })
}

fn prompt_monitor(prompt: &str, monitors: &[&Monitor], default_index: usize) -> Result<usize> {
    let choices: Vec<Choice> = monitors
        .iter()
        .map(|monitor| Choice::new(&monitor.name, monitor.description.trim()))
        .collect();
    prompt_choice(prompt, &choices, default_index)
}

fn prompt_placed_monitor(
    prompt: &str,
    monitors: &[PlacedMonitor],
    default_index: usize,
) -> Result<usize> {
    let choices: Vec<Choice> = monitors
        .iter()
        .map(|monitor| Choice::new(&monitor.name, &monitor.selector))
        .collect();
    prompt_choice(prompt, &choices, default_index)
}

fn prompt_direction() -> Result<Direction> {
    let choice = prompt_choice(
        "Direction",
        &[
            Choice::new("right", "to the right of the reference monitor"),
            Choice::new("left", "to the left of the reference monitor"),
            Choice::new("above", "above the reference monitor"),
            Choice::new("below", "below the reference monitor"),
        ],
        0,
    )?;

    Ok(match choice {
        0 => Direction::Right,
        1 => Direction::Left,
        2 => Direction::Above,
        3 => Direction::Below,
        _ => unreachable!(),
    })
}

fn prompt_align(direction: Direction) -> Result<Align> {
    let choices = match direction {
        Direction::Left | Direction::Right => [
            Choice::new("top", "align top edges"),
            Choice::new("center", "center vertically"),
            Choice::new("bottom", "align bottom edges"),
        ],
        Direction::Above | Direction::Below => [
            Choice::new("left", "align left edges"),
            Choice::new("center", "center horizontally"),
            Choice::new("right", "align right edges"),
        ],
    };

    let choice = prompt_choice("Alignment", &choices, 0)?;
    Ok(match choice {
        0 => Align::Start,
        1 => Align::Center,
        2 => Align::End,
        _ => unreachable!(),
    })
}

fn prompt_text(prompt: &str, default: Option<&str>) -> Result<String> {
    loop {
        print_prompt(prompt, default)?;
        let input = read_line()?;
        let value = if input.trim().is_empty() {
            default.unwrap_or("").to_string()
        } else {
            input.trim().to_string()
        };

        if !value.is_empty() {
            return Ok(value);
        }
    }
}

fn prompt_yes_no(prompt: &str, default: bool) -> Result<bool> {
    let default_label = if default { "Y/n" } else { "y/N" };
    loop {
        print!("{prompt} [{default_label}]: ");
        io::stdout().flush()?;
        let input = read_line()?.to_lowercase();
        let input = input.trim();
        if input.is_empty() {
            return Ok(default);
        }
        match input {
            "y" | "yes" => return Ok(true),
            "n" | "no" => return Ok(false),
            _ => println!("Please answer yes or no."),
        }
    }
}

fn prompt_choice(prompt: &str, choices: &[Choice], default_index: usize) -> Result<usize> {
    if choices.is_empty() {
        bail!("no choices available for {prompt}");
    }

    for (index, choice) in choices.iter().enumerate() {
        if choice.description.is_empty() {
            println!("  {}. {}", index + 1, choice.label);
        } else {
            println!("  {}. {} - {}", index + 1, choice.label, choice.description);
        }
    }

    loop {
        let default_label = (default_index + 1).to_string();
        print_prompt(prompt, Some(&default_label))?;
        let input = read_line()?;
        let trimmed = input.trim();
        if trimmed.is_empty() {
            return Ok(default_index);
        }

        let selected = trimmed
            .parse::<usize>()
            .ok()
            .and_then(|value| value.checked_sub(1));
        if let Some(selected) = selected {
            if selected < choices.len() {
                return Ok(selected);
            }
        }

        println!("Please choose a number from 1 to {}.", choices.len());
    }
}

fn print_prompt(prompt: &str, default: Option<&str>) -> Result<()> {
    match default {
        Some(default) => print!("{prompt} [{default}]: "),
        None => print!("{prompt}: "),
    }
    io::stdout().flush()?;
    Ok(())
}

fn read_line() -> Result<String> {
    let mut input = String::new();
    io::stdin().read_line(&mut input)?;
    Ok(input)
}

struct Choice {
    label: String,
    description: String,
}

impl Choice {
    fn new(label: &str, description: &str) -> Self {
        Self {
            label: label.to_string(),
            description: description.to_string(),
        }
    }
}
