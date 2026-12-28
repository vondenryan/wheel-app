//! Descoberta local. Não executa arquivos nem percorre o disco inteiro.
use base64::{engine::general_purpose::STANDARD, Engine};
use serde::Serialize;
use std::{
    collections::BTreeSet,
    env, fs,
    os::windows::fs::MetadataExt,
    path::{Path, PathBuf},
};
use winreg::{enums::HKEY_CURRENT_USER, RegKey};

#[derive(Serialize, Debug)]
pub struct Game {
    name: String,
    source: &'static str,
    apps: Vec<String>,
    cover: Option<String>,
}

#[tauri::command]
pub async fn installed_games() -> Result<Vec<Game>, String> {
    tauri::async_runtime::spawn_blocking(scan)
        .await
        .map_err(|_| "Não foi possível buscar jogos.".into())
}

fn entries(dir: &Path) -> impl Iterator<Item = PathBuf> {
    fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
}

fn local(path: &Path) -> bool {
    let b = path.as_os_str().as_encoded_bytes();
    b.len() > 2 && b[0].is_ascii_alphabetic() && b[1] == b':' && path.is_absolute()
}

fn ordinary(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|m| m.file_attributes() & 0x400 == 0)
}

fn read(path: &Path) -> String {
    if !fs::metadata(path).is_ok_and(|m| m.len() < 4_000_000) {
        return String::new();
    }
    fs::read_to_string(path).unwrap_or_default()
}

fn fields<'a>(text: &'a str, key: &'a str) -> impl Iterator<Item = String> + 'a {
    text.lines().filter_map(move |line| {
        let mut parts = line.split('"');
        if !parts.nth(1)?.eq_ignore_ascii_case(key) {
            return None;
        }
        Some(parts.nth(1)?.replace("\\\\", "\\"))
    })
}

fn cover(cache: &Path, id: &str) -> Option<String> {
    let dir = cache.join(id);
    let mut paths = vec![cache.join(format!("{id}_header.jpg"))];
    for sub in entries(&dir)
        .filter(|p| p.is_dir() && ordinary(p))
        .take(24)
        .chain([dir.clone()])
    {
        paths.extend(["library_header.jpg", "header.jpg", "library_hero.jpg"].map(|n| sub.join(n)));
    }
    paths.sort_by_key(|p| p.ends_with("library_hero.jpg"));
    paths.into_iter().find_map(|p| {
        if !ordinary(&p) || fs::metadata(&p).ok()?.len() > 400_000 {
            return None;
        }
        let bytes = fs::read(p).ok()?;
        bytes
            .starts_with(&[255, 216, 255])
            .then(|| format!("data:image/jpeg;base64,{}", STANDARD.encode(bytes)))
    })
}

// Prioriza o simulador em vez do inicializador. Mostra as alternativas na interface.
fn candidates(root: &Path, launch: &str) -> Vec<String> {
    let mut pending = vec![(root.to_owned(), 0)];
    let mut found = vec![];
    let mut budget = 5000;
    while let Some((dir, depth)) = pending.pop() {
        if budget == 0 {
            break;
        }
        for entry in fs::read_dir(&dir).into_iter().flatten().flatten() {
            let path = entry.path();
            budget -= 1;
            if budget == 0 {
                break;
            }
            let name = path.file_name().unwrap().to_string_lossy();
            let lower = name.to_ascii_lowercase();
            let Ok(kind) = entry.file_type() else {
                continue;
            };
            if kind.is_dir() && ordinary(&path) {
                if depth < 5
                    && (depth == 0
                        || matches!(
                            lower.as_str(),
                            "bin"
                                | "binaries"
                                | "win64"
                                | "win32"
                                | "win_x64"
                                | "win_x86"
                                | "x64"
                                | "x86"
                                | "shipping"
                                | "content"
                                | "retail"
                                | "game"
                                | "release"
                        ))
                    && !matches!(
                        lower.as_str(),
                        "engine"
                            | "redist"
                            | "_commonredist"
                            | "support"
                            | "tools"
                            | "sdk"
                            | "system"
                            | "server"
                            | "apps"
                            | "contentcache"
                            | "data"
                            | "mods"
                            | "__installer"
                    )
                {
                    pending.push((path, depth + 1));
                }
                continue;
            }
            if !kind.is_file()
                || !lower.ends_with(".exe")
                || [
                    "unins",
                    "bssndrpt",
                    "placeholderstub",
                    "set-up",
                    "oem.exe",
                    "photoshop.exe",
                    "_eac.exe",
                    "setup",
                    "install",
                    "crash",
                    "helper",
                    "report",
                    "server",
                    "redist",
                    "anticheat",
                    "service",
                    "updater",
                    "benchmark",
                    "diagnostic",
                    "acshowroom",
                    "ac_cef",
                    "actools.",
                    "protected_game",
                    "adapter",
                    "makespritefont",
                    "statisticsreader",
                ]
                .iter()
                .any(|v| lower.contains(v))
            {
                continue;
            }
            let rank = if lower.contains("win64-shipping") || lower == "acs.exe" {
                0
            } else if lower == launch {
                1
            } else if lower.contains("launch")
                || lower == "assettocorsa.exe"
                || lower.contains("x86")
            {
                4
            } else if depth == 0 {
                2
            } else {
                3
            };
            found.push((rank, name.into_owned()));
        }
    }
    found.sort();
    let mut seen = BTreeSet::new();
    found
        .into_iter()
        .map(|(_, s)| s)
        .filter(|s| seen.insert(s.to_ascii_lowercase()))
        .take(20)
        .collect()
}

fn scan() -> Vec<Game> {
    let mut games = vec![];
    let mut seen = BTreeSet::new();
    let mut add = |name: String, source, dir: PathBuf, launch: &str, art: Option<(&Path, &str)>| {
        if !local(&dir) || !ordinary(&dir) || !dir.is_dir() || name.trim().is_empty() {
            return;
        }
        let apps = candidates(&dir, launch);
        if apps.is_empty() || !seen.insert(apps[0].to_ascii_lowercase()) {
            return;
        }
        let cover = art
            .filter(|_| games.len() < 100)
            .and_then(|(cache, id)| cover(cache, id));
        games.push(Game {
            name,
            source,
            apps,
            cover,
        });
    };
    let mut steam = BTreeSet::new();
    if let Ok(key) = RegKey::predef(HKEY_CURRENT_USER).open_subkey(r"Software\Valve\Steam") {
        if let Ok(path) = key.get_value::<String, _>("SteamPath") {
            steam.insert(PathBuf::from(path.replace('/', "\\")));
        }
    }
    for key in ["ProgramFiles(x86)", "ProgramFiles"] {
        if let Some(root) = env::var_os(key) {
            steam.insert(PathBuf::from(root).join("Steam"));
        }
    }
    for root in steam.into_iter().filter(|p| local(p) && p.is_dir()) {
        let cache = root.join("appcache/librarycache");
        let vdf = read(&root.join("steamapps/libraryfolders.vdf"));
        let mut libraries = BTreeSet::from([root]);
        libraries.extend(fields(&vdf, "path").map(PathBuf::from).filter(|p| local(p)));
        for lib in libraries {
            let base = lib.join("steamapps");
            for file in entries(&base).filter(|p| p.extension().is_some_and(|e| e == "acf")) {
                let text = read(&file);
                let get = |k| fields(&text, k).next().unwrap_or_default();
                let id = get("appid");
                let folder = get("installdir");
                if id.is_empty()
                    || !id.bytes().all(|b| b.is_ascii_digit())
                    || matches!(
                        id.as_str(),
                        "228980" | "431960" | "365670" | "1905180" | "250820"
                    )
                    || Path::new(&folder).file_name() != Some(folder.as_ref())
                {
                    continue;
                }
                add(
                    get("name"),
                    "Steam",
                    base.join("common").join(folder),
                    "",
                    Some((&cache, &id)),
                );
            }
        }
    }
    let epic = PathBuf::from(env::var_os("ProgramData").unwrap_or_default())
        .join("Epic/EpicGamesLauncher/Data/Manifests");
    for file in entries(&epic).filter(|p| p.extension().is_some_and(|e| e == "item")) {
        let Ok(v) = serde_json::from_str::<serde_json::Value>(&read(&file)) else {
            continue;
        };
        if v["bIsIncompleteInstall"] == true || v["bIsApplication"] == false {
            continue;
        }
        let get = |key: &str| v[key].as_str().unwrap_or("");
        let launch = Path::new(get("LaunchExecutable"))
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_ascii_lowercase();
        add(
            get("DisplayName").into(),
            "Epic Games",
            get("InstallLocation").into(),
            &launch,
            None,
        );
    }
    for drive in 'C'..='Z' {
        let root = format!("{drive}:\\");
        let wide: Vec<u16> = root.encode_utf16().chain([0]).collect();
        // SAFETY: raiz UTF-16 terminada em zero. Só percorre discos fixos.
        if unsafe { windows_sys::Win32::Storage::FileSystem::GetDriveTypeW(wide.as_ptr()) } != 3 {
            continue;
        }
        for (folder, source) in [
            ("XboxGames", "Xbox"),
            ("Games", "Local"),
            ("GOG Games", "GOG"),
            ("Epic Games", "Epic Games"),
            ("Program Files/Epic Games", "Epic Games"),
            ("Program Files (x86)/GOG Galaxy/Games", "GOG"),
        ] {
            let base = Path::new(&root).join(folder);
            if !ordinary(&base) {
                continue;
            }
            for dir in entries(&base) {
                let name = dir.file_name().unwrap().to_string_lossy().into_owned();
                add(name, source, dir, "", None);
            }
        }
    }
    games.sort_by_key(|g| g.name.to_lowercase());
    games
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn steam_paths() {
        assert_eq!(
            fields(r#""path" "D:\\SteamLibrary""#, "path")
                .next()
                .unwrap(),
            r"D:\SteamLibrary"
        );
    }
    #[test]
    fn simulator_before_launcher_and_reporter() {
        let dir = env::temp_dir().join(format!("wheel-scan-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let files = ["Launch Sim.exe", "BsSndRpt64.exe", "Sim.exe"];
        for name in files {
            fs::write(dir.join(name), []).unwrap();
        }
        let result = candidates(&dir, "");
        for name in files {
            fs::remove_file(dir.join(name)).unwrap();
        }
        fs::remove_dir(dir).unwrap();
        assert_eq!(result, ["Sim.exe", "Launch Sim.exe"]);
    }

    #[test]
    #[ignore = "verificação manual das bibliotecas locais"]
    fn local_library() {
        for g in scan() {
            println!(
                "{} {} {:?} art={}",
                g.source,
                g.name,
                g.apps,
                g.cover.is_some()
            );
        }
    }
}
