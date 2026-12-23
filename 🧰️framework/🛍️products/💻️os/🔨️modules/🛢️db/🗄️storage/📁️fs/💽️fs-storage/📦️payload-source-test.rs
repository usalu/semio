use super::*;
use db_io_driver::{block_on_ready, close_db_io_payload_source, db_io_test_pool, read_db_io_payload_source};

fn retire(mut pages: DbIoPages) -> Vec<u8> {
    let mut bytes = Vec::new();
    for index in 0..pages.page_count() { bytes.extend_from_slice(pages.page(index).unwrap()); }
    while pages.close_step().unwrap().is_some() {}
    bytes
}

#[semio_framework_async_macros::async_test]
async fn pinned_source_reads_the_law_range_and_refuses_delete_until_released() {
    let law: serde_json::Value = serde_json::from_str(include_str!("📦️payload-source.json")).unwrap();
    let text = law["text"].as_str().unwrap().as_bytes();
    let (offset, length) = (law["offset"].as_u64().unwrap(), law["length"].as_u64().unwrap() as u32);
    let root = std::env::temp_dir().join(format!("db-fs-payload-source-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    block_on_ready(async {
        let storage = FsStorage::open(db_io_test_pool(), &root).await.unwrap();
        let mut writer = DbIoPageWriter::try_reserve(1).unwrap();
        assert_eq!(writer.write_fragment(text).unwrap(), text.len());
        let hash = storage.put(writer.finish().unwrap()).await.unwrap();
        let mut source = storage.open_payload_source(&hash).await.unwrap();
        assert_eq!(source.length(), text.len() as u64);
        let read = retire(read_db_io_payload_source(&mut source, offset, length).await.unwrap());
        assert_eq!(read, law["expected"].as_str().unwrap().as_bytes());
        assert_eq!(read, std::fs::read(payload_path(&root, &hash)).unwrap()[offset as usize..][..length as usize]);
        assert!(read_db_io_payload_source(&mut source, offset, text.len() as u32).await.is_err());
        assert!(matches!(storage.delete(&hash).await, Err(DbError::Unavailable(_))));
        close_db_io_payload_source(source).await.unwrap();
        drop(storage.open_payload_source(&hash).await.unwrap());
        storage.delete(&hash).await.unwrap();
        assert!(matches!(storage.open_payload_source(&hash).await, Err(DbError::NotFound(_))));
        storage.close().await
    }).await.unwrap();
    std::fs::remove_dir_all(root).unwrap();
}
