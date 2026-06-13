mod cli;
mod config;
mod hyprctl;
mod layout;
mod monitor;
mod profile;
mod wizard;

fn main() -> anyhow::Result<()> {
    cli::run()
}
