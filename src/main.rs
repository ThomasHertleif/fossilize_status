use anyhow::{Context, Result};
use clap::Parser;
use std::time::Duration;
use std::{process::Command, thread::sleep};
use tracing::{info, instrument};
use tracing_subscriber::{
    fmt::format::FmtSpan, layer::SubscriberExt as _, util::SubscriberInitExt as _,
};

mod app_list;
mod cache;
use crate::cache::{cache_applist, get_or_cache};

#[derive(Parser)]
struct Args {
    #[clap(short, long, default_value_t = false)]
    watch: bool,
}

#[instrument]
fn get_steam_app_id() -> Option<String> {
    // return Some("220".to_string());
    let output = Command::new("ps").args(["-ef"]).output().ok()?;
    let stdout = String::from_utf8_lossy(&output.stdout);

    for line in stdout.lines() {
        if line.to_lowercase().contains("fossilize_replay")
            && line.contains("steamapps/shadercache/")
        {
            let parts: Vec<&str> = line.split("steamapps/shadercache/").collect();
            if parts.len() > 1 {
                let path_parts: Vec<&str> = parts[1].split('/').collect();
                if !path_parts.is_empty() {
                    return Some(path_parts[0].to_string());
                }
            }
        }
    }

    None
}

#[instrument]
fn get_game_name(app_id: u64) -> Result<Option<String>> {
    // Search for the app in the app list
    let data = get_or_cache().context("get data")?;
    if let Some(app) = data.find_app(app_id) {
        return Ok(Some(app.name.clone()));
    }

    // If app not found in cache, try updating cache
    let data = cache_applist().context("refresh cache")?;
    if let Some(app) = data.find_app(app_id) {
        return Ok(Some(app.name.clone()));
    }

    Ok(None)
}

fn main() -> Result<()> {
    let args = Args::parse();

    tracing_subscriber::Registry::default()
        .with(
            tracing_subscriber::fmt::Layer::default()
                .with_span_events(FmtSpan::CLOSE)
                .with_target(true)
                .with_thread_ids(true)
                .with_writer(std::io::stderr),
        )
        .init();

    if args.watch {
        info!("Watching for fossilize process");
        loop {
            match get_steam_app_id() {
                Some(app_id) => {
                    info!("Found Steam App ID: {}", app_id);
                    let app_id: u64 = app_id.parse().expect("invalid id");

                    match get_game_name(app_id)? {
                        Some(game_name) => info!("Game Name: {}", game_name),
                        None => info!("Could not find game name"),
                    }

                    sleep(Duration::from_millis(10_000));
                }
                None => {
                    info!("No fossilize process found");
                    sleep(Duration::from_millis(10_000));
                }
            }
        }
    }

    match get_steam_app_id() {
        Some(app_id) => {
            info!("Found Steam App ID: {}", app_id);
            let app_id: u64 = app_id.parse().expect("invalid id");

            match get_game_name(app_id)? {
                Some(game_name) => info!("Game Name: {}", game_name),
                None => info!("Could not find game name"),
            }
        }
        None => info!("No fossilize process found"),
    }

    Ok(())
}
