//! 🔬️ Unit tests of os-store-sync-native; the work package moves the tests of its sources here.

#[cfg(not(target_arch = "wasm32"))]
mod folder_golden {
    use crate::FolderEventLogStorage;

    struct TestDirectory(std::path::PathBuf);

    impl TestDirectory {
        fn new() -> Self {
            let nonce = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
            let path = std::env::temp_dir().join(format!("semio-folder-golden-{}-{nonce}", std::process::id()));
            std::fs::create_dir(&path).unwrap();
            Self(path)
        }
    }

    impl Drop for TestDirectory {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[semio_framework_async_macros::async_test]
    async fn native_folder_reads_the_shared_browser_archive_frame_and_latest_pair() {
        let frames = include_bytes!("../../../../../🧑‍💻dev/🧪️tests/📜️event-log-stream/🧫️archive-frame.bin");
        let first_length = u64::from_le_bytes(frames[8..16].try_into().unwrap()) as usize + 24;
        let dir = TestDirectory::new();
        std::fs::create_dir(dir.0.join(".semio")).unwrap();
        let path = dir.0.join(".semio/events.semio");
        std::fs::write(&path, &frames[..first_length]).unwrap();
        let storage = FolderEventLogStorage::new(dir.0.clone());
        assert_eq!(storage.read_archive("doc-1").await.unwrap(), Some(vec![0, 1, 127, 128, 255]));
        std::fs::write(path, frames).unwrap();
        assert_eq!(storage.read_archive("doc-1").await.unwrap(), None);
    }

}
