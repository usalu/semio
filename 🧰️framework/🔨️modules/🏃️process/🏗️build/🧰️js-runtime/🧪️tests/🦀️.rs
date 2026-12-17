use super::*;

#[test]
fn shared_lookup_cases() {
    let root = std::env::current_dir().unwrap().join(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GIS-PLUGIN-END-TO-END/🗑️generated/js-runtime").join(std::process::id().to_string());
    for row in include_str!("cases.tsv").lines() {
        let fields: Vec<_> = row.split('\t').collect();
        let case = root.join(fields[0]);
        let dirs = [case.join("install/bin"), case.join("first"), case.join("second")];
        for (index, dir) in dirs.iter().enumerate() {
            std::fs::create_dir_all(dir).unwrap();
            if fields[index + 1] == "1" {
                let file = dir.join(if cfg!(windows) { "bun.exe" } else { "bun" });
                std::fs::write(&file, b"fixture").unwrap();
                #[cfg(unix)] { use std::os::unix::fs::PermissionsExt; std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o755)).unwrap(); }
            }
        }
        let path = std::env::join_paths(&dirs[1..]).unwrap().into_string().unwrap();
        let install = case.join("install").to_string_lossy().into_owned();
        let actual = runtime(&|key| match key { "BUN_INSTALL" => Some(install.clone()), "PATH" => Some(path.clone()), _ => None });
        let expected = match fields[4] { "install" => Some(&dirs[0]), "first" => Some(&dirs[1]), "second" => Some(&dirs[2]), "none" => None, _ => panic!("unknown fixture result") };
        assert_eq!(actual.as_ref().and_then(|path| path.parent()), expected.map(PathBuf::as_path), "{}", fields[0]);
    }
    std::fs::remove_dir_all(root).unwrap();
}
