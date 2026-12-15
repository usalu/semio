use std::path::PathBuf;

/// 🔎️ The JavaScript runtime that runs the TypeScript scripts native tools start (replica sidecars, the unit-cache chain of `repo cargo`): the cached bun of the machine, newest first (`SEMIO_FLEET_SIDECAR_RUNTIME` overrides it).
/// @see ../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🚪️launch/🟦️.ts
pub fn runtime(environment: &dyn Fn(&str) -> Option<String>) -> Option<PathBuf> {
    if let Some(given) = environment("SEMIO_FLEET_SIDECAR_RUNTIME") { return Some(PathBuf::from(given)); }
    let home = environment("HOME").or_else(|| environment("USERPROFILE")).map(PathBuf::from)?;
    let cache = [home.join("Library/Caches/semio/runtimes/bun"), PathBuf::from(environment("XDG_CACHE_HOME").unwrap_or_else(|| home.join(".cache").to_string_lossy().into_owned())).join("semio/runtimes/bun"), PathBuf::from(environment("LOCALAPPDATA").unwrap_or_default()).join("semio/runtimes/bun")];
    let name = if cfg!(windows) { "bun.exe" } else { "bun" };
    cache.iter().flat_map(|root| std::fs::read_dir(root).into_iter().flatten().flatten()).map(|entry| entry.path().join(name)).filter_map(|path| Some((std::fs::metadata(&path).ok()?.modified().ok()?, path))).max().map(|(_, path)| path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_override_wins_and_the_newest_cached_bun_is_found() {
        let given = |name: &str| (name == "SEMIO_FLEET_SIDECAR_RUNTIME").then(|| "/x/bun".to_owned());
        assert_eq!(runtime(&given), Some(PathBuf::from("/x/bun")));
        let home = std::env::temp_dir().join(format!("js-runtime-{}", std::process::id()));
        let name = if cfg!(windows) { "bun.exe" } else { "bun" };
        let cache = home.join(".cache/semio/runtimes/bun");
        for digest in ["a", "b"] { std::fs::create_dir_all(cache.join(digest)).unwrap(); std::fs::write(cache.join(digest).join(name), b"").unwrap(); std::thread::sleep(std::time::Duration::from_millis(30)); }
        let environment = |variable: &str| match variable { "HOME" => Some(home.to_string_lossy().into_owned()), "XDG_CACHE_HOME" => Some(home.join(".cache").to_string_lossy().into_owned()), _ => None };
        assert_eq!(runtime(&environment), Some(cache.join("b").join(name)));
        let _ = std::fs::remove_dir_all(&home);
        assert_eq!(runtime(&|_| None), None);
    }
}
