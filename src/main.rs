use anyhow::{Context, Result};
use clap::Parser;
use std::time::Duration;
use std::{process::Command, thread::sleep};
use tracing::{info, instrument};
use tracing_subscriber::{
    filter::LevelFilter, fmt::format::FmtSpan, layer::SubscriberExt as _,
    util::SubscriberInitExt as _,
};

mod steam;
use crate::steam::{find_game_name, find_progress};

#[derive(Parser)]
struct Args {
    /// Keep running, re-checking every 10 seconds
    #[clap(short, long)]
    watch: bool,
    /// Look up a specific App ID instead of detecting the running process
    #[clap(short, long)]
    app_id: Option<u64>,
}

const POLL_INTERVAL: Duration = Duration::from_secs(10);

/// Extracts the App ID from the first `fossilize_replay` line in `ps` output.
fn parse_app_id(ps_output: &str) -> Option<u64> {
    ps_output
        .lines()
        .filter(|line| line.to_lowercase().contains("fossilize_replay"))
        .find_map(|line| {
            let (_, path) = line.split_once("steamapps/shadercache/")?;
            path.split('/').next()?.parse().ok()
        })
}

#[instrument]
fn get_steam_app_id() -> Result<Option<u64>> {
    let output = Command::new("ps")
        .args(["-ef"])
        .output()
        .context("run ps")?;

    Ok(parse_app_id(&String::from_utf8_lossy(&output.stdout)))
}

fn report_game_name(app_id: u64) -> Result<()> {
    match find_game_name(app_id)? {
        Some(game_name) => info!("Game Name: {}", game_name),
        None => info!("Could not find game name, is the game installed?"),
    }
    Ok(())
}

fn check_running_process() -> Result<()> {
    match get_steam_app_id()? {
        Some(app_id) => {
            info!("Found Steam App ID: {}", app_id);
            report_game_name(app_id)?;
            if let Some(percent) = find_progress(app_id)? {
                info!("Progress: {}%", percent);
            }
            Ok(())
        }
        None => {
            info!("No fossilize process found");
            Ok(())
        }
    }
}

fn main() -> Result<()> {
    let args = Args::parse();

    tracing_subscriber::Registry::default()
        .with(LevelFilter::INFO)
        .with(
            tracing_subscriber::fmt::Layer::default()
                .with_span_events(FmtSpan::CLOSE)
                .with_writer(std::io::stderr),
        )
        .init();

    if let Some(app_id) = args.app_id {
        info!("App ID: {}", app_id);
        return report_game_name(app_id);
    }

    if args.watch {
        info!("Watching for fossilize process");
        loop {
            check_running_process()?;
            sleep(POLL_INTERVAL);
        }
    }

    check_running_process()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_app_id_from_ps_output() {
        let ps = "user 1 0 bash\nuser 2 1 fossilize_replay /x/steamapps/shadercache/220/fozpipelinesv6/a.foz";
        assert_eq!(parse_app_id(ps), Some(220));
    }

    #[test]
    fn ignores_unrelated_processes() {
        assert_eq!(
            parse_app_id("user 1 0 ls /x/steamapps/shadercache/220/"),
            None
        );
    }
}
