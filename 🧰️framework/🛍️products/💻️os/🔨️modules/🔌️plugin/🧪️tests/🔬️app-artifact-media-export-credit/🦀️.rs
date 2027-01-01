#[cfg(test)]
use semio_framework::MediaForm;
#[cfg(test)]
use semio_framework::MediaClass;
mod artifact_media_export_credit_tests {
    use super::*;

    #[test]
    fn segmented_output_accepts_exact_cap_and_rejects_plus_one_or_foreign_authority() {
        let chunks = ArtifactOutputChunks::new(4);
        assert!(chunks.take_chunk().is_err());
        assert_eq!(chunks.push(vec![1, 2, 3, 4]), Ok(4));
        assert!(chunks.push(vec![5]).is_err());
        assert_eq!(chunks.seal(), Ok(4));
        assert_eq!(chunks.chunks_remaining(), 1);

        let foreign = ArtifactOutputChunks::new(4);
        assert_eq!(foreign.push(vec![1, 2, 3, 4]), Ok(4));
        assert_eq!(foreign.seal(), Ok(4));
        let result = ArtifactMediaExportResult::structured(MediaType { class: MediaClass::TwoD, form: MediaForm::Vector }, "", "application/octet-stream", foreign.clone()).expect("sealed foreign result");
        assert!(validate_media_export_structure(&result, &chunks, 4, 4).is_err());
        let download = ArtifactDownloadOutput::new("exact.bin", "application/octet-stream", Some("base64".into()), foreign).expect("bounded sealed download");
        assert!(download.notices.is_empty());
        let download = download.with_notices(vec!["exact.bin\nwall w1: no layer".into()]).expect("bounded notices");
        assert_eq!(download.notices, ["exact.bin\nwall w1: no layer"]);
        assert_eq!(download.handle_encoding(), "semio-segmented-handle-v1:base64");
        assert!(download.with_notices(vec!["x".repeat(ARTIFACT_OUTPUT_METADATA_BYTES + 1)]).is_err());

        assert_eq!(chunks.take_chunk().expect("sealed output"), Some(vec![1, 2, 3, 4]));
        assert_eq!(chunks.take_chunk().expect("drained output"), None);
        let oversized = ArtifactOutputChunks::new(ARTIFACT_OUTPUT_CHUNK_BYTES + 1);
        assert!(oversized.push(vec![0; ARTIFACT_OUTPUT_CHUNK_BYTES + 1]).is_err());
    }

    #[test]
    fn final_poll_credit_accepts_maximum_and_rejects_plus_one_without_allocating_media() {
        let credit = ArtifactMediaExportCredit::new(8);
        let chunks = ArtifactOutputChunks::new(8);
        assert_eq!(chunks.push(b"123456".to_vec()), Ok(6));
        assert_eq!(chunks.seal(), Ok(6));
        assert_eq!(credit.credit(8), Ok(8));
        assert_eq!(credit.validate_terminal(), Ok(8));
        let maximum = ArtifactMediaExportResult::structured(MediaType { class: MediaClass::TwoD, form: MediaForm::Vector }, "2d", "application/json", chunks.clone()).expect("sealed maximum result");
        assert!(validate_media_export_structure(&maximum, &chunks, credit.bytes(), 8).is_ok());
        assert!(credit.credit(1).is_err());
        assert!(credit.validate_terminal().is_err());

        let under_credited = ArtifactMediaExportCredit::new(8);
        assert_eq!(under_credited.credit(8), Ok(8));
        let plus_one_chunks = ArtifactOutputChunks::new(9);
        assert_eq!(plus_one_chunks.push(b"1234567".to_vec()), Ok(7));
        assert_eq!(plus_one_chunks.seal(), Ok(7));
        let plus_one = ArtifactMediaExportResult::structured(maximum.media_type, "2d", "application/json", plus_one_chunks.clone()).expect("sealed plus-one result");
        assert!(validate_media_export_structure(&plus_one, &plus_one_chunks, under_credited.bytes(), 8).is_err());
    }

    #[test]
    fn terminal_credit_refuses_a_previously_drained_result() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️undrained-media.json")).unwrap();
        let maximum = fixture["maximum"].as_u64().unwrap() as usize;
        let credited = fixture["creditedBytes"].as_u64().unwrap() as usize;
        let chunks = ArtifactOutputChunks::new(maximum);
        for page in fixture["pages"].as_array().unwrap() {
            chunks.push(page.as_array().unwrap().iter().map(|n| n.as_u64().unwrap() as u8).collect()).unwrap();
        }
        chunks.seal().unwrap();
        let result = ArtifactMediaExportResult::structured(MediaType { class: MediaClass::TwoD, form: MediaForm::Vector }, fixture["schema"].as_str().unwrap(), "application/json", chunks.clone()).unwrap();
        assert_eq!(fixture["before"], "accept");
        assert!(validate_media_export_structure(&result, &chunks, credited, maximum).is_ok());
        chunks.take_chunk().unwrap().unwrap();
        assert_eq!(fixture["afterOne"], "refuse");
        assert!(validate_media_export_structure(&result, &chunks, credited, maximum).is_err());
        chunks.take_chunk().unwrap().unwrap();
        assert_eq!(fixture["afterAll"], "refuse");
        assert!(validate_media_export_structure(&result, &chunks, credited, maximum).is_err());
    }

    #[test]
    fn segmented_output_preallocates_exact_former_growth_boundary_and_drains_terminal_storage_to_zero() {
        const SLOTS: usize = 65;
        let maximum = SLOTS * ARTIFACT_OUTPUT_CHUNK_BYTES;
        let chunks = ArtifactOutputChunks::new(maximum);
        assert_eq!(chunks.slot_capacity(), SLOTS);
        for index in 0..SLOTS {
            assert_eq!(chunks.push(vec![index as u8; ARTIFACT_OUTPUT_CHUNK_BYTES]), Ok((index + 1) * ARTIFACT_OUTPUT_CHUNK_BYTES));
        }
        assert!(chunks.push(vec![0]).is_err());
        assert_eq!(chunks.seal(), Ok(maximum));
        for index in 0..SLOTS {
            assert_eq!(chunks.take_chunk().expect("preadmitted slot"), Some(vec![index as u8; ARTIFACT_OUTPUT_CHUNK_BYTES]));
        }
        assert_eq!(chunks.chunks_remaining(), 0);
        assert_eq!(chunks.take_chunk().expect("terminal queue"), None);

        struct DropSentinel(std::sync::Arc<std::sync::atomic::AtomicUsize>);
        impl Drop for DropSentinel {
            fn drop(&mut self) {
                self.0.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            }
        }
        let drops = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let mut queue = ArtifactFixedQueue::new(SLOTS);
        for _ in 0..SLOTS {
            assert!(queue.push(DropSentinel(drops.clone())).is_ok());
        }
        for _ in 0..SLOTS {
            drop(queue.pop().expect("sentinel slot"));
        }
        assert_eq!(drops.load(std::sync::atomic::Ordering::SeqCst), SLOTS);
        drop(queue);
        assert_eq!(drops.load(std::sync::atomic::Ordering::SeqCst), SLOTS, "dropping a fully drained maximum-slot queue must not revisit capacity slots");
    }

    #[test]
    fn segmented_output_seal_is_linearly_ordered_with_push() {
        let chunks = ArtifactOutputChunks::new(ARTIFACT_OUTPUT_CHUNK_BYTES);
        let state = chunks.laws_hold_state().expect("exclusive producer authority");
        let contender = chunks.clone();
        let result = std::thread::spawn(move || contender.seal()).join().expect("seal contender returns");
        assert_eq!(result.expect_err("seal must not race an active producer").code.0, "interactive-job.segmented-output-busy");
        assert!(!chunks.is_sealed());
        drop(state);
        assert_eq!(chunks.push(vec![1; ARTIFACT_OUTPUT_CHUNK_BYTES]), Ok(ARTIFACT_OUTPUT_CHUNK_BYTES));
        assert_eq!(chunks.seal(), Ok(ARTIFACT_OUTPUT_CHUNK_BYTES));
        assert_eq!(chunks.bytes(), ARTIFACT_OUTPUT_CHUNK_BYTES);
    }

    #[test]
    fn installed_snapshot_supplier_retains_exact_source_until_paid_close(){crate::document_media_test_hosts::document_media_unit_1::tests::media_original_installed_snapshot_source_and_paid_close()}

}
