//! Looks up game names in the manifests of the local Steam installation.

use std::{
    env, fs,
    path::{Path, PathBuf},
};

use anyhow::{Context, Result};
use tracing::instrument;

/// Steam installation directories, relative to `$HOME`.
const STEAM_ROOTS: [&str; 3] = [
    ".local/share/Steam",
    ".steam/steam",
    ".var/app/com.valvesoftware.Steam/.local/share/Steam",
];

/// Returns the values of all `"key"  "value"` lines in a Valve KeyValues file.
fn vdf_values<'a>(text: &'a str, key: &'a str) -> impl Iterator<Item = String> + 'a {
    text.lines().filter_map(move |line| {
        let rest = line.trim().strip_prefix('"')?.strip_prefix(key)?;
        let value = rest.strip_prefix('"')?.trim_start();
        let value = value.strip_prefix('"')?.strip_suffix('"')?;
        Some(value.replace("\\\"", "\"").replace("\\\\", "\\"))
    })
}

/// All `steamapps` directories: the default ones plus any extra libraries.
fn library_dirs(home: &Path) -> Vec<PathBuf> {
    let mut dirs = Vec::new();

    for root in STEAM_ROOTS {
        let steamapps = home.join(root).join("steamapps");
        // A missing file just means Steam is not installed at this location.
        let libraries =
            fs::read_to_string(steamapps.join("libraryfolders.vdf")).unwrap_or_default();
        let extra = vdf_values(&libraries, "path").map(|path| Path::new(&path).join("steamapps"));
        dirs.extend(std::iter::once(steamapps.clone()).chain(extra));
    }

    dirs
}

fn find_in_libraries(dirs: &[PathBuf], app_id: u64) -> Option<String> {
    let file_name = format!("appmanifest_{app_id}.acf");

    dirs.iter().find_map(|dir| {
        let manifest = fs::read_to_string(dir.join(&file_name)).ok()?;
        vdf_values(&manifest, "name").next()
    })
}

/// Returns the name of an installed game, or `None` if it is not installed.
#[instrument]
pub fn find_game_name(app_id: u64) -> Result<Option<String>> {
    let home = env::var_os("HOME").context("HOME is not set")?;
    Ok(find_in_libraries(&library_dirs(Path::new(&home)), app_id))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_game_in_extra_library() {
        let home = env::temp_dir().join(format!("fossilize_status_test_{}", std::process::id()));
        let main = home.join(".local/share/Steam/steamapps");
        let extra = home.join("Games With Spaces");
        fs::create_dir_all(&main).unwrap();
        fs::create_dir_all(extra.join("steamapps")).unwrap();
        fs::write(
            main.join("libraryfolders.vdf"),
            format!("\t\t\"path\"\t\t\"{}\"\n", extra.display()),
        )
        .unwrap();
        fs::write(
            extra.join("steamapps/appmanifest_220.acf"),
            "\t\"appid\"\t\t\"220\"\n\t\"name\"\t\t\"The \\\"Best\\\" Game\"\n",
        )
        .unwrap();

        let dirs = library_dirs(&home);
        let found = find_in_libraries(&dirs, 220);
        let missing = find_in_libraries(&dirs, 440);
        fs::remove_dir_all(&home).unwrap();

        assert_eq!(found.as_deref(), Some("The \"Best\" Game"));
        assert_eq!(missing, None);
    }
}
