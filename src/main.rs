use anyhow::{Context, Result};
use clap::Parser;
use std::time::Duration;
use std::{process::Command, thread::sleep};
use tracing::{instrument, level_filters::LevelFilter};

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

/// The line shown to the user, e.g. `Resident Evil 6: 2%`.
fn status_line(app_id: u64, name: Option<String>, percent: Option<u8>) -> String {
    let name = name.unwrap_or_else(|| format!("Unknown game (App ID {app_id})"));
    match percent {
        Some(percent) => format!("{name}: {percent}%"),
        None => name,
    }
}

fn check_running_process() -> Result<()> {
    match get_steam_app_id()? {
        Some(app_id) => {
            let line = status_line(app_id, find_game_name(app_id)?, find_progress(app_id)?);
            println!("{line}");
        }
        None => println!("No shaders are compiling"),
    }
    Ok(())
}

fn main() -> Result<()> {
    let args = Args::parse();

    // Results go to stdout; only problems are logged, to stderr.
    tracing_subscriber::fmt()
        .with_max_level(LevelFilter::WARN)
        .with_writer(std::io::stderr)
        .init();

    if let Some(app_id) = args.app_id {
        println!("{}", status_line(app_id, find_game_name(app_id)?, None));
        return Ok(());
    }

    if args.watch {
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
    fn formats_status_line() {
        let name = Some("Resident Evil 6".to_string());
        assert_eq!(status_line(221040, name, Some(2)), "Resident Evil 6: 2%");
        assert_eq!(status_line(1, None, None), "Unknown game (App ID 1)");
    }

    #[test]
    fn ignores_unrelated_processes() {
        assert_eq!(
            parse_app_id("user 1 0 ls /x/steamapps/shadercache/220/"),
            None
        );
    }
}
