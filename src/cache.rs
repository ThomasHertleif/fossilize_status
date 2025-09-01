use std::{
    env,
    fs::{self, File},
    io::BufWriter,
    path::PathBuf,
};

use anyhow::{Context, Result};
use tracing::{info, instrument};

use crate::app_list::AppList;

fn get_cache_dir() -> PathBuf {
    let cache_base_dir = env::var("XDG_CACHE_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|_| {
            let home = env::var("HOME").unwrap_or("~".to_string());
            PathBuf::from(home).join(".cache")
        });

    cache_base_dir.join("fossilize_status")
}

fn get_cache_filename() -> PathBuf {
    get_cache_dir().join("steam_applist.json")
}

#[instrument]
fn get_cached() -> Result<AppList> {
    fn read() -> Result<String> {
        fs::read_to_string(get_cache_filename()).context("failed to read file")
    }

    fn parse(text: String) -> Result<AppList> {
        serde_json::from_str::<AppList>(&text).context("failed to parse file")
    }

    read().and_then(parse)
}

#[instrument]
pub fn cache_applist() -> Result<AppList> {
    let res: AppList =
        reqwest::blocking::get("https://api.steampowered.com/ISteamApps/GetAppList/v2/")
            .context("fetching")?
            .json()
            .context("parsing")?;

    fs::create_dir_all(get_cache_dir()).context("create cache dir")?;

    let file = BufWriter::new(File::create(get_cache_filename())?);
    serde_json::to_writer(file, &res).context("writing json file")?;

    Ok(res)
}

pub fn get_or_cache() -> Result<AppList> {
    get_cached().or_else(|error| {
        info!(?error, "could not read cached thingy gonna cache");
        cache_applist()
    })
}
