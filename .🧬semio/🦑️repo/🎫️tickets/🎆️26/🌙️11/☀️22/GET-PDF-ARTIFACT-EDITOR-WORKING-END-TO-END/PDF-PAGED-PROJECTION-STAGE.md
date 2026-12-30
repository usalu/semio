# Detached PDF-shaped paged projection regression

Stage only; append this test to the existing Pack borrowed document cursor test module at 🧰️framework/🔨️modules/🎒️pack/🌱️value/🛫️encode/🫳️borrowed/🎒️document/⏳️cursor/🧪️tests/🦀️.rs after the existing chunk fixtures. It uses that module's actual imports, `turn`, `exact`, `close`, and `encode_document`. This is a proposed source insertion, not mounted or compiled. RecordBytes is the same concrete type as the explicitly spelled paged type below, avoiding reliance on whether the alias is re-exported by that test's crate.

```rust
#[derive(Debug,PartialEq,DslRecord)]
struct AttachmentOracle {
    file: String,
    role: String,
    #[dsl(base64)]
    data: Vec<u8>,
}

struct AttachmentProjected {
    file: String,
    role: String,
    data: semio_framework_value::paged::PagedBytes<{isize::MAX as usize}>,
}

static ATTACHMENT_FIELDS: [F;3] = [
    F::new(0,"file",B::Text),
    F::new(1,"role",B::Text),
    F::new(2,"data",B::Bytes64),
];

impl semio_framework_dsl_record::native_encoding::FieldProjectionSource for AttachmentProjected {
    fn projection_view(&self,path:&[usize])->Result<semio_framework_dsl_record::native_encoding::FieldProjectionView<'_>,semio_framework_value::ValueError> {
        use semio_framework_dsl_record::native_encoding::FieldProjectionView as V;
        match path {
            [] => Ok(V::Record(&[0,1,2])),
            [0] => Ok(V::Text(&self.file)),
            [1] => Ok(V::Text(&self.role)),
            [2] => Ok(V::BytesSource(&self.data)),
            _ => Err(semio_framework_dsl_record::native_encoding::projection_path_error()),
        }
    }
}

#[test]
fn borrowed_pack_document_attachment_identity_and_paged_payload_match_native_oracle() {
    let spec=BorrowedRecordSpec{keyword:None,layout:RecordLayout::Inline,fields:&ATTACHMENT_FIELDS};
    for length in [0usize,1,8193] {
        let bytes:Vec<u8>=(0..length).map(|i|((i*37+11)%251) as u8).collect();
        let owners=[
            AttachmentProjected{file:"file-a".into(),role:"role-a".into(),data:semio_framework_value::paged::PagedBytes::try_from_slice(&bytes).unwrap()},
            AttachmentProjected{file:"file-b".into(),role:"role-b".into(),data:semio_framework_value::paged::PagedBytes::try_from_slice(&bytes).unwrap()},
        ];
        let semio_framework_dsl_record::Shape::Record(make)=AttachmentOracle::shape() else { panic!("Record") };
        let mut documents=Vec::new();
        for owner in &owners {
            let oracle=AttachmentOracle{file:owner.file.clone(),role:owner.role.clone(),data:bytes.clone()};
            let FieldValue::Record(record)=oracle.to_value() else { panic!("Record") };
            let expected=encode_document(&(make.ordinary)(),&record,&Default::default()).unwrap();
            let original=owner.data.retained_bytes().backing_ptr(0);
            let mut cursor=BorrowedPackDocumentCursor::default();
            let mut output=[0;64];
            let mut actual=Vec::new();
            for _ in 0..10_000_000 {
                let grant=exact(&cursor);
                let(step,birth,free)=turn(grant,|effect|cursor.advance(owner,spec,&mut output,effect).unwrap());
                assert_eq!((birth,free),(step.progress.retained_capacity_bytes,0));
                assert!(step.progress.fits(grant));
                actual.extend_from_slice(&output[..step.written_bytes]);
                if step.complete { break; }
            }
            let complete=cursor.is_complete();
            close(&mut cursor);
            assert!(complete);
            assert_eq!(actual,expected);
            assert_eq!(blake3::hash(&actual),blake3::hash(&expected));
            assert_eq!(owner.data.retained_bytes().backing_ptr(0),original);
            documents.push(actual);
            for stop in [0,1,32,256] {
                let mut cursor=BorrowedPackDocumentCursor::default();
                let mut prefix=Vec::new();
                for _ in 0..stop {
                    let step=turn(exact(&cursor),|effect|cursor.advance(owner,spec,&mut output,effect)).0.unwrap();
                    prefix.extend_from_slice(&output[..step.written_bytes]);
                    if step.complete { break; }
                }
                assert!(expected.starts_with(&prefix));
                close(&mut cursor);
                assert_eq!(owner.data.retained_bytes().backing_ptr(0),original);
            }
        }
        assert_ne!(documents[0],documents[1]);
    }
}
```

The two independently allocated owners deliberately have the same payload and different file and role metadata; each has its own derived ordinary record oracle. The metadata therefore cannot silently come from the other owner. Bytes are cold fixture construction and clones occur only in the oracle. BLAKE3 compares complete output and the existing companion chunk test independently checks the chunk digest against the input; neither establishes funded shared ownership, actual PDF encoding, file identity authorization, or streaming ingestion. The borrowed cursor is explicitly closed on every path. The 8193-byte case is meant to cross page boundaries; confirm the page backing size before treating it as proof of multiple allocations. Verify empty backing pointer access and the field ordering against the live harness on compilation; do not infer compilation from this stage.

No compiler was run. The live harness anchors for PagedChunkOriginal, exact, close, and the existing standard chunk test each occur exactly once. Once the insertion is mounted and capacity admits, the exact test entrypoint is `repo test-rust -- semio-framework-pack-record-encode-cursor::borrowed_document::tests::borrowed_pack_document_attachment_identity_and_paged_payload_match_native_oracle`. The library declares borrowed_document and its nested tests module directly; verify runner discovery when executed. Existing `borrowed_pack_document_standard_chunks_preserve_original_and_independent_hash` and `borrowed_pack_document_chunk_frontiers_cancel_with_exact_original_retirement` provide the companion third-party hash and frontier controls.
