//! 🧪️ Blob HTTP frames preserve DB page boundaries and byte order.
use super::*;

#[tokio::test]
async fn blob_http_body_preserves_original_page_bytes() {
    let contract: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let modulus = contract["modulus"].as_u64().unwrap() as usize;
    for row in contract["cases"].as_array().unwrap() {
        let length = row["length"].as_u64().unwrap() as usize;
        let expected: Vec<u8> = (0..length).map(|offset| (offset % modulus) as u8).collect();
        let pages = db::storage::db_io_copy_pages(&expected).unwrap().await.unwrap();
        let address = semio_hub_runtime::support::parse_content_hash(row["blake3"].as_str().unwrap()).unwrap();
        verify_http_blob_upload(&address, &expected).await.unwrap();
        let (body_length, body) = db_io_pages_into_http_body(&address, pages).await.unwrap();
        assert_eq!(body_length, length);
        let mut frames = body.into_data_stream();
        let mut cursor = 0;
        for chunk_size in row["frames"].as_array().unwrap() {
            let frame = frames.next().await.unwrap().unwrap();
            let size = chunk_size.as_u64().unwrap() as usize;
            assert_eq!(frame.len(), size);
            assert_eq!(frame.as_ref(), &expected[cursor..cursor + size]);
            cursor += size;
        }
        assert!(frames.next().await.is_none());
        assert_eq!(cursor, length);
        if let Some(offset) = row["corruptOffset"].as_u64() {
            let mut corrupted = expected;
            corrupted[offset as usize] ^= 1;
            assert!(matches!(verify_http_blob_upload(&address, &corrupted).await, Err(db::DbError::InvalidArgument(_))));
            let pages = db::storage::db_io_copy_pages(&corrupted).unwrap().await.unwrap();
            assert!(matches!(db_io_pages_into_http_body(&address, pages).await, Err(db::DbError::Corrupt(_))));
        }
    }
}
