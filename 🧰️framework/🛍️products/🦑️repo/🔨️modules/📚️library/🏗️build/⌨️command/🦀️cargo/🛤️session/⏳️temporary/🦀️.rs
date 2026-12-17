//! ⏳️ Keeps compiler session scratch on the native temporary path.

use std::path::Path;

pub(super) const UNIX_TEMPORARY_ROOT: &str = "/tmp";
const UNIX_SOCKET_BYTES: usize = 100;

/// 📏️ Uses the short system root when a Unix broker socket would exceed its path budget.
pub(super) fn session_root<'a>(temporary: &'a Path, name: &str, unix_socket: bool) -> &'a Path {
    if unix_socket && temporary.join(name).join("broker.sock").as_os_str().len() >= UNIX_SOCKET_BYTES {
        Path::new(UNIX_TEMPORARY_ROOT)
    } else {
        temporary
    }
}

#[cfg(test)]
#[test]
fn broker_directory_uses_the_portable_platform_and_byte_vectors() {
    for row in include_str!("🧪️tests/🔣️.csv").lines().skip(1) {
        let fields: Vec<_> = row.split(',').collect();
        let [platform, character, count, bytes, fallback] = fields.as_slice() else { panic!("{row}") };
        let component = character.repeat(count.parse().unwrap());
        let root = Path::new(&component);
        assert_eq!(root.join("session").join("broker.sock").as_os_str().len(), bytes.parse::<usize>().unwrap(), "{row}");
        let expected = if *fallback == "true" { Path::new(UNIX_TEMPORARY_ROOT) } else { root };
        assert_eq!(session_root(root, "session", *platform == "unix"), expected, "{row}");
    }
}
