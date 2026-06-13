use std::path::PathBuf;

use anyhow::{bail, Context, Result};
use clap::{Parser, Subcommand};

use crate::{config::Paths, hyprctl, profile::ProfileStore};

#[derive(Debug, Parser)]
#[command(
    name = "hyprmonitor",
    version,
    about = "Ergonomic Hyprland monitor profiles"
)]
struct Cli {
    #[arg(long, global = true, value_name = "PATH", help = "Profile store path")]
    profiles_file: Option<PathBuf>,

    #[arg(
        long,
        global = true,
        value_name = "PATH",
        help = "Hyprland monitors.lua path"
    )]
    monitors_file: Option<PathBuf>,

    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// List monitors detected by Hyprland.
    List {
        /// Print raw parsed monitor data as JSON.
        #[arg(long)]
        json: bool,
    },

    /// Show details for one monitor.
    Show { output: String },

    /// Save the current Hyprland monitor state as a profile.
    Save { profile: String },

    /// List saved profiles.
    Profiles,

    /// Print the generated Hyprland 0.55 Lua monitor config for a profile.
    Generate { profile: String },

    /// Write a saved profile to ~/.config/hypr/monitors.lua.
    Apply {
        profile: String,

        /// Print the generated Lua instead of writing it.
        #[arg(long)]
        dry_run: bool,
    },

    /// Guided profile creation.
    Wizard {
        /// Profile name to save as. If omitted, the wizard asks for one.
        #[arg(long)]
        profile: Option<String>,

        /// Write the generated profile to monitors.lua after saving it.
        #[arg(long)]
        apply: bool,

        /// Print generated Lua instead of writing monitors.lua when applying.
        #[arg(long)]
        dry_run: bool,
    },

    /// Print the files hyprmonitor will read/write.
    Paths,
}

pub fn run() -> Result<()> {
    let cli = Cli::parse();
    let paths = Paths::new(cli.profiles_file, cli.monitors_file)?;

    match cli.command {
        Command::List { json } => list_monitors(json),
        Command::Show { output } => show_monitor(&output),
        Command::Save { profile } => save_current_profile(&paths, &profile),
        Command::Profiles => list_profiles(&paths),
        Command::Generate { profile } => generate_profile(&paths, &profile),
        Command::Apply { profile, dry_run } => apply_profile(&paths, &profile, dry_run),
        Command::Wizard {
            profile,
            apply,
            dry_run,
        } => run_wizard(&paths, profile, apply, dry_run),
        Command::Paths => {
            println!("profiles: {}", paths.profiles_file.display());
            println!("monitors: {}", paths.monitors_file.display());
            Ok(())
        }
    }
}

fn list_monitors(json: bool) -> Result<()> {
    let monitors = hyprctl::monitors()?;

    if json {
        println!("{}", serde_json::to_string_pretty(&monitors)?);
        return Ok(());
    }

    if monitors.is_empty() {
        println!("No monitors reported by hyprctl.");
        return Ok(());
    }

    for monitor in monitors {
        let status = if monitor.disabled {
            "disabled"
        } else {
            "active"
        };
        let focus = if monitor.focused { " focused" } else { "" };
        let mode = monitor
            .current_mode_string()
            .unwrap_or_else(|| "unknown-mode".to_string());
        let position = if monitor.disabled {
            "disabled".to_string()
        } else {
            format!("{}x{}", monitor.x, monitor.y)
        };

        println!(
            "{:<10} {:<8} {:<18} pos {:<12} scale {:<5}{}",
            monitor.name,
            status,
            mode,
            position,
            monitor.effective_scale(),
            focus
        );

        if !monitor.description.trim().is_empty() {
            println!("  desc: {}", monitor.description.trim());
        }
    }

    Ok(())
}

fn show_monitor(output: &str) -> Result<()> {
    let monitors = hyprctl::monitors()?;
    let monitor = monitors
        .iter()
        .find(|monitor| monitor.matches(output))
        .with_context(|| format!("no monitor matched '{output}'"))?;

    println!("output:      {}", monitor.name);
    println!("selector:    {}", monitor.stable_selector());
    println!("description: {}", monitor.description.trim());
    println!("make:        {}", monitor.make.trim());
    println!("model:       {}", monitor.model.trim());
    println!("serial:      {}", monitor.serial.trim());
    println!("disabled:    {}", monitor.disabled);
    println!("focused:     {}", monitor.focused);
    println!("scale:       {}", monitor.effective_scale());
    println!("transform:   {}", monitor.transform);

    if let Some(mode) = monitor.current_mode_string() {
        println!("mode:        {mode}");
    }

    if !monitor.disabled {
        println!("position:    {}x{}", monitor.x, monitor.y);
    }

    if !monitor.mirror_of.trim().is_empty() && monitor.mirror_of != "none" {
        println!("mirror of:   {}", monitor.mirror_of);
    }

    if !monitor.available_modes.is_empty() {
        println!("available modes:");
        for mode in &monitor.available_modes {
            println!("  {mode}");
        }
    }

    Ok(())
}

fn save_current_profile(paths: &Paths, profile_name: &str) -> Result<()> {
    let monitors = hyprctl::monitors()?;
    let profile = crate::profile::Profile::from_current(&monitors);

    let mut store = ProfileStore::load(&paths.profiles_file)?;
    store.insert(profile_name, profile);
    store.save(&paths.profiles_file)?;

    println!(
        "saved profile '{profile_name}' to {}",
        paths.profiles_file.display()
    );
    Ok(())
}

fn list_profiles(paths: &Paths) -> Result<()> {
    let store = ProfileStore::load(&paths.profiles_file)?;

    if store.profiles.is_empty() {
        println!("No saved profiles in {}", paths.profiles_file.display());
        return Ok(());
    }

    for (name, profile) in store.profiles {
        println!("{name} ({} monitors)", profile.monitors.len());
    }

    Ok(())
}

fn generate_profile(paths: &Paths, profile_name: &str) -> Result<()> {
    let store = ProfileStore::load(&paths.profiles_file)?;
    let profile = store
        .profiles
        .get(profile_name)
        .with_context(|| format!("profile '{profile_name}' does not exist"))?;

    print!("{}", profile.to_lua(Some(profile_name)));
    Ok(())
}

fn apply_profile(paths: &Paths, profile_name: &str, dry_run: bool) -> Result<()> {
    let store = ProfileStore::load(&paths.profiles_file)?;
    let profile = store
        .profiles
        .get(profile_name)
        .with_context(|| format!("profile '{profile_name}' does not exist"))?;

    let lua = profile.to_lua(Some(profile_name));
    if dry_run {
        print!("{lua}");
        return Ok(());
    }

    profile.write_lua_file(&paths.monitors_file, Some(profile_name))?;
    println!(
        "wrote profile '{profile_name}' to {}",
        paths.monitors_file.display()
    );
    Ok(())
}

fn run_wizard(
    paths: &Paths,
    profile_name: Option<String>,
    force_apply: bool,
    dry_run: bool,
) -> Result<()> {
    let monitors = hyprctl::monitors()?;
    let outcome = crate::wizard::run(&monitors, profile_name.as_deref(), force_apply)?;

    if outcome.profile_name.trim().is_empty() {
        bail!("profile name cannot be empty");
    }

    let mut store = ProfileStore::load(&paths.profiles_file)?;
    store.insert(&outcome.profile_name, outcome.profile.clone());
    store.save(&paths.profiles_file)?;
    println!(
        "saved profile '{}' to {}",
        outcome.profile_name,
        paths.profiles_file.display()
    );

    if outcome.apply || dry_run {
        if dry_run {
            print!("{}", outcome.profile.to_lua(Some(&outcome.profile_name)));
        } else {
            outcome
                .profile
                .write_lua_file(&paths.monitors_file, Some(&outcome.profile_name))?;
            println!(
                "wrote profile '{}' to {}",
                outcome.profile_name,
                paths.monitors_file.display()
            );
        }
    }

    Ok(())
}
