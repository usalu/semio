//! 🔏️ Publishes UTF-8 text through an exclusively created sibling and a single rename.

use std::{fs, io::{self, Write}, path::Path, sync::atomic::{AtomicU64, Ordering}};

static NEXT: AtomicU64 = AtomicU64::new(0);

/// 📨️ Returns false when cancellation occurs before publication.
pub fn write_text_atomic(path: &Path, text: &str, cancelled: &dyn Fn() -> bool) -> io::Result<bool> {
    let name = path.file_name().ok_or_else(|| io::Error::other("missing file name"))?;
    let parent = path.parent().unwrap_or(Path::new("."));
    loop {
        if cancelled() { return Ok(false); }
        let serial = NEXT.fetch_add(1, Ordering::Relaxed);
        let stage = parent.join(format!(".repo-write-{}-{serial:x}.tmp", std::process::id()));
        if name.eq_ignore_ascii_case(stage.file_name().unwrap()) { continue; }
        let mut file = match fs::OpenOptions::new().create_new(true).write(true).open(&stage) {
            Ok(file) => file,
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(error),
        };
        let written = file.write_all(text.as_bytes());
        drop(file);
        let result = written.and_then(|()| {
            if cancelled() { return Ok(false); }
            fs::rename(&stage, path).map(|()| true)
        });
        if !matches!(result, Ok(true)) { let _ = fs::remove_file(stage); }
        return result;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_replacement_and_cancellation_preserve_the_verdict() {
        let data: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/verdict.json")).unwrap();
        let parent = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map_or_else(std::env::temp_dir, std::path::PathBuf::from);
        fs::create_dir_all(&parent).unwrap();
        let root = parent.join(format!("atomic-verdict-{}", std::process::id()));
        fs::create_dir(&root).unwrap();
        let path = root.join("result.json");
        let (first, second) = (data["first"].as_str().unwrap(), data["second"].as_str().unwrap());
        assert!(write_text_atomic(&path, first, &|| false).unwrap());
        let polls = std::cell::Cell::new(0);
        assert!(!write_text_atomic(&path, second, &|| { polls.set(polls.get()+1); polls.get()==2 }).unwrap());
        assert_eq!(fs::read_to_string(&path).unwrap(), first);
        assert!(write_text_atomic(&path, second, &|| false).unwrap());
        assert_eq!(fs::read_to_string(&path).unwrap(), second);
        assert_eq!(fs::read_dir(&root).unwrap().count(), 1);
        let barrier = std::sync::Barrier::new(3);
        std::thread::scope(|threads| {
            for body in [first, second] {
                let (barrier, path) = (&barrier, &path);
                threads.spawn(move || {
                    barrier.wait();
                    for _ in 0..32 { assert!(write_text_atomic(path, body, &|| false).unwrap()); }
                });
            }
            barrier.wait();
            for _ in 0..64 {
                let observed = fs::read_to_string(&path).unwrap();
                assert!(observed == first || observed == second);
            }
        });
        let directory = root.join("directory");
        fs::create_dir(&directory).unwrap();
        assert!(write_text_atomic(&directory, second, &|| false).is_err());
        assert_eq!(fs::read_dir(&root).unwrap().count(), 2);
        fs::remove_dir_all(root).unwrap();
    }
}
