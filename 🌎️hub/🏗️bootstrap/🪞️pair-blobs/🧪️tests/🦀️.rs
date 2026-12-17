//! 🧪️ Blob HTTP frames preserve DB page boundaries and byte order.
use super::*;

#[tokio::test]
async fn blob_http_body_preserves_original_page_bytes() {
    let contract: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let modulus = contract["modulus"].as_u64().unwrap() as usize;
    for row in contract["cases"].as_array().unwrap() {
        let length = row["length"].as_u64().unwrap() as usize;
        let expected: Vec<u8> = (0..length).map(|offset| (offset % modulus) as u8).collect();
        let address = semio_hub_runtime::support::parse_content_hash(row["blake3"].as_str().unwrap()).unwrap();
        let pages = receive_http_blob_upload(&address, Some(length as u64), Body::from(expected.clone())).await.unwrap();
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
            assert!(matches!(receive_http_blob_upload(&address, None, Body::from(corrupted.clone())).await, Err(db::DbError::InvalidArgument(_))));
            let pages = db::storage::db_io_copy_pages(&corrupted).unwrap().await.unwrap();
            assert!(matches!(db_io_pages_into_http_body(&address, pages).await, Err(db::DbError::Corrupt(_))));
        }
    }
}

#[tokio::test]
async fn blob_http_source_stream_preserves_pages_and_releases_abandoned_owner() {
    let contract: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let modulus = contract["modulus"].as_u64().unwrap() as usize;
    let pool = Arc::new(semio_framework_async::WorkerPool::new(semio_framework_async::WorkerPoolConfig::new(
        semio_framework_async::ProcessKind::HeadlessBatch, 2,
    )));
    let storage = db::storage::MemoryStorage::new(pool).await.unwrap();
    for row in contract["cases"].as_array().unwrap() {
        let length = row["length"].as_u64().unwrap() as usize;
        let expected: Vec<u8> = (0..length).map(|offset| (offset % modulus) as u8).collect();
        let pages = db::storage::db_io_copy_pages(&expected).unwrap().await.unwrap();
        let address = storage.put(pages).await.unwrap();
        let expected_address = semio_hub_runtime::support::parse_content_hash(row["blake3"].as_str().unwrap()).unwrap();
        assert_eq!(address, expected_address);

        let source = storage.open_payload_source(&address).await.unwrap();
        let (body_length, body) = db_io_payload_source_into_http_body(&address, source).await.unwrap();
        assert_eq!(body_length, length);
        let mut frames = body.into_data_stream();
        let mut cursor = 0;
        for chunk_size in row["frames"].as_array().unwrap() {
            let frame = frames.next().await.unwrap().unwrap();
            let size = chunk_size.as_u64().unwrap() as usize;
            assert_eq!(frame.as_ref(), &expected[cursor..cursor + size]);
            cursor += size;
        }
        assert!(frames.next().await.is_none());
        assert_eq!(cursor, length);

        if let Some(cancel_at) = row["cancelAt"].as_u64() {
            let mut source = storage.open_payload_source(&address).await.unwrap();
            let mut progress = Vec::new();
            let result = verify_db_io_payload_source(&address, &mut source, HUB_BLOB_MAX_BYTES as u64, |offset| {
                progress.push(offset);
                if offset >= cancel_at { return Err(db::DbError::Unavailable("fixture cancelled source scan".into())); }
                Ok(())
            }).await;
            assert!(matches!(result, Err(db::DbError::Unavailable(_))));
            assert_eq!(progress.last(), Some(&cancel_at));
            drop(source);
        }

        if row["corruptOffset"].is_number() {
            let source = storage.open_payload_source(&address).await.unwrap();
            let wrong_address = db::ContentHash([0; 32]);
            assert!(matches!(db_io_payload_source_into_http_body(&wrong_address, source).await, Err(db::DbError::Corrupt(_))));

            let source = storage.open_payload_source(&address).await.unwrap();
            let (_, body) = db_io_payload_source_into_http_body(&address, source).await.unwrap();
            assert!(matches!(storage.delete(&address).await, Err(db::DbError::Unavailable(_))));
            drop(body);
        }
        storage.delete(&address).await.unwrap();
    }
    storage.close().await.unwrap();
}

#[tokio::test]
async fn blob_upload_stream_checks_length_and_address_before_returning_pages() {
    let contract: serde_json::Value = serde_json::from_str(include_str!("🔣️upload.json")).unwrap();
    assert_eq!(contract["pageBytes"].as_u64(), Some(db::storage::DB_IO_PAGE_BYTES as u64));
    assert_eq!(contract["maximumBytes"].as_u64(), Some(HUB_BLOB_MAX_BYTES as u64));
    for case in contract["cases"].as_array().unwrap() {
        let declared = case["declared"].as_u64();
        let name = case["name"].as_str().unwrap();
        let mut offset = 0usize;
        let mut bytes = Vec::new();
        let parts: Vec<_> = case["parts"].as_array().unwrap().iter().map(|size| {
            let size = size.as_u64().unwrap() as usize;
            let part: Vec<u8> = (offset..offset + size).map(|pos| (pos % 251) as u8).collect();
            offset += size;
            bytes.extend_from_slice(&part);
            Ok::<_, std::io::Error>(Bytes::from(part))
        }).collect();
        let mut address = db::ContentHash(*semio_framework_hash::Hasher::new().update(&bytes).finalize().as_bytes());
        if case["wrongDigest"].as_bool() == Some(true) { address.0[0] ^= 1; }
        let upload = receive_http_blob_upload(&address, declared, Body::from_stream(futures::stream::iter(parts))).await;
        match case["outcome"].as_str().unwrap() {
            "accepted" => {
                let mut pages = upload.unwrap_or_else(|error| panic!("{name}: {error}"));
                assert_eq!(pages.len() as u64, case["length"].as_u64().unwrap(), "{name}");
                let restored: Vec<_> = (0..pages.page_count()).flat_map(|index| pages.page(index).unwrap().iter().copied()).collect();
                assert_eq!(restored, bytes, "{name}");
                retire_http_blob_pages(&mut pages).await.unwrap();
            }
            "limit" => assert!(matches!(upload, Err(db::DbError::LimitExceeded(_))), "{name}"),
            "extent" | "digest" => assert!(matches!(upload, Err(db::DbError::InvalidArgument(_))), "{name}"),
            outcome => panic!("unknown upload fixture outcome {outcome}"),
        }
    }
}
