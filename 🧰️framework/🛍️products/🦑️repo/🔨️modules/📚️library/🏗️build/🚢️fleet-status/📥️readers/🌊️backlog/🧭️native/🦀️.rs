//! 🧭️ The native collector of the replica backlog: the bounded read-only projections of the replica events, lags and tails of the shared worktree.
//!
//! @see ../../🔌️context/🧭️native/🦀️.rs the light part the collector shares

pub use context::native::*;

#[path = "../../../../../../🤝️shared-worktree/🔁️replica/🌊️backlog/🦀️.rs"]
pub mod backlog;

/// 🌊️ The bounded backlog collectors of the shared worktree, opened to the readers of the other crates.
pub mod collect {
    use serde_json::Value;
    use std::io::{self, Read};
    use std::path::{Path, PathBuf};
    use std::sync::mpsc::Sender;

    pub fn backlog(base: PathBuf, now: u64, cache_file: Option<PathBuf>, send: Sender<Value>) -> io::Result<()> { super::backlog::collect(base, now, cache_file, send) }
    pub fn lag(base: PathBuf, share: bool, workspace: Option<PathBuf>, send: Sender<Value>) -> io::Result<()> { super::backlog::lag::collect(base, share, workspace, send) }
    pub fn tail(base: &Path, input: impl Read, send: Sender<Value>) -> io::Result<()> { super::backlog::tail::collect(base, input, send) }
    pub fn gaps(base: PathBuf, input: impl Read, send: Sender<Value>) -> io::Result<()> { super::backlog::tail::collect_gaps(base, input, send) }
    pub fn published_heads(root: PathBuf, input: impl Read) -> io::Result<Value> { super::backlog::lag::read_published_heads(root, input) }
}

#[cfg(test)]
mod tests {
    use super::collect::published_heads;
    use serde_json::json;
    use std::fs::{create_dir_all, remove_dir_all, write};

    fn request(origins: &[&str]) -> std::io::Cursor<Vec<u8>> { std::io::Cursor::new(json!(origins).to_string().into_bytes()) }

    fn root(name: &str) -> std::path::PathBuf {
        let root = std::env::temp_dir().join(format!("semio-lag-heads-{}-{name}", std::process::id()));
        let _ = remove_dir_all(&root);
        create_dir_all(root.join("v1/origins")).expect("origins directory");
        root
    }

    #[test]
    fn the_published_head_policy_is_carried_by_the_runtime_schema() {
        let root = root("policy");
        assert_eq!(published_heads(root.clone(), request(&[])).expect("empty request"), json!({"type":"heads","heads":{}}));
        let _ = remove_dir_all(root);
    }

    #[test]
    fn an_origin_without_records_reads_as_no_head_and_never_panics() {
        let root = root("missing");
        let reading = published_heads(root.clone(), request(&["g1-m09"])).expect("missing origin");
        assert!(reading == json!({"type":"heads","heads":{}}) || reading == json!({"type":"declined"}), "{reading}");
        let _ = remove_dir_all(root);
    }

    #[test]
    fn a_partial_head_record_reads_as_declined_and_never_panics() {
        let root = root("partial");
        create_dir_all(root.join("v1/origins/g1-m09")).expect("origin directory");
        write(root.join("v1/origins/g1-m09/head.json"), "{\"originId\":\"g1-m09\",\"cur").expect("partial head");
        assert_eq!(published_heads(root.clone(), request(&["g1-m09"])).expect("partial origin"), json!({"type":"declined"}));
        let _ = remove_dir_all(root);
    }
}
