use semio_s_artifact_stdio_zip_opc::{schema::snapshot::ZipCentralHeaderMetadata, schema::snapshot::ZipEntry, schema::snapshot::ZipEntryMetadata, schema::snapshot::ZipExtraField, schema::snapshot::ZipLocalHeaderMetadata};
use semio_s_artifact_stdio_zip_opc::{ZipSnapshot, STDIO_ZIP_DOCUMENT_SCHEMA};
use semio_s_artifact_stdio_zip_opc::standards::v2_0::subsets::base::io::*;
use semio_framework_test_fixtures::fixture_text;
use std::io::Read;


#[test]
fn central_directory_locator_yields_while_crossing_a_maximum_length_comment() {
    let comment = vec![b'a'; usize::from(u16::MAX)];
    let bytes = build_raw_zip(Vec::new(), &comment);
    let reference = zip::ZipArchive::new(std::io::Cursor::new(&bytes)).expect("independent archive reader");
    assert_eq!(reference.comment(), comment);
    let mut locator = ZipDirectoryLocator::new(bytes.len()).unwrap();
    assert_eq!(locator.advance(&bytes, 0).unwrap(), (0, false));
    assert!(locator.directory(&bytes).unwrap().is_none());
    let mut candidates = 0;
    for _ in 0..=comment.len() {
        let (used, found) = locator.advance(&bytes, 7).unwrap();
        assert!((1..=7).contains(&used));
        candidates += used;
        if found { break; }
    }
    assert_eq!(candidates, comment.len() + 1);
    assert_eq!(locator.advance(&bytes, 7).unwrap(), (0, true));
    let directory = locator.directory(&bytes).unwrap().unwrap();
    assert_eq!(directory.comment.as_bytes(), reference.comment());
    assert_eq!(directory.count, reference.len());
    assert_eq!(directory, open_zip_directory(&bytes).unwrap());
    assert!(locator.directory(&bytes[..bytes.len() - 1]).is_err());
}


#[test]
fn zip64_locator_requires_a_complete_record_before_the_locator() {
    let cases: serde_json::Value = serde_json::from_str(fixture_text!("../../../🏅️standards/🔖️2.0/🪆️subsets/🧱️base/🚪️io/🧪️tests/🧫️fixtures/🧭️zip64-record/🔣️.json")).unwrap();
    for case in cases.as_array().unwrap() {
        let bytes: Vec<_> = case["archive"].as_array().unwrap().iter().map(|byte| u8::try_from(byte.as_u64().unwrap()).unwrap()).collect();
        let directory = open_zip_directory(&bytes);
        let expected = &case["directory"];
        if expected.is_null() {
            assert!(directory.is_err(), "{}", case["name"]);
            assert!(inspect_zip_central_entry_headers(&bytes).is_err(), "{}", case["name"]);
        } else {
            let directory = directory.unwrap();
            assert_eq!(serde_json::json!({"count":directory.count,"offset":directory.offset,"end":directory.end}), *expected);
        }
    }
}

#[test]
fn central_directory_count_boundary_uses_classic_or_zip64() {
    let cases: serde_json::Value = serde_json::from_str(fixture_text!("../../../🏅️standards/🔖️2.0/🪆️subsets/🧱️base/🚪️io/🧪️tests/🧫️fixtures/🧭️zip64-record/📊️count-boundary.json")).unwrap();
    for case in cases.as_array().unwrap() {
        let count = usize::try_from(case["count"].as_u64().unwrap()).unwrap();
        let entries = (0..count).map(|index| RawZipEntry {
            name: index.to_string().into_bytes(),
            data: Vec::new(), method: 0, flags: 0, extra: Vec::new(),
            comment: if index + 1 == count && case["locator_bytes_in_comment"] == true {
                b"PK\x06\x07\0\0\0\0\0\0\0\0\0\0\0\0\x01\0\0\0".to_vec()
            } else {
                Vec::new()
            },
            use_descriptor: false, force_zip64_sentinel: false,
        }).collect();
        let bytes = build_raw_zip(entries, b"");
        assert_eq!(case["zip64"], count > usize::from(u16::MAX));
        assert_eq!(open_zip_directory(&bytes).unwrap().count, count);
        assert_eq!(inspect_zip_central_entry_headers(&bytes).unwrap().len(), count);
    }
}

//#region Fixtures
/// 🏗️ Hand-assembles a real ZIP byte stream exercising: stored + deflate methods, a
/// UTF-8-named entry (bit 11 set, non-ASCII name), a CP437-named entry (bit 11 unset,
/// high-byte name), a data-descriptor entry (bit 3, sizes trailing the payload), a ZIP64
/// entry (sentineled sizes resolved via the 0x0001 extra record), an extra field of an
/// unrecognized id (kept verbatim), a per-entry comment, and an archive comment.
struct RawZipEntry {
    name: Vec<u8>,
    data: Vec<u8>,
    method: u16,
    flags: u16,
    extra: Vec<u8>,
    comment: Vec<u8>,
    use_descriptor: bool,
    force_zip64_sentinel: bool,
}

fn build_raw_zip(entries: Vec<RawZipEntry>, archive_comment: &[u8]) -> Vec<u8> {
    let mut locals = Vec::new();
    let mut central = Vec::new();
    for e in &entries {
        let payload = match e.method {
            8 => semio_s_artifact_stdio_deflate::standards::v_rfc1950::subsets::any::io::deflate_raw(&e.data),
            _ => e.data.clone(),
        };
        let crc = crc32(&e.data);
        let (comp_field, uncomp_field, extra) = if e.force_zip64_sentinel {
            let mut zip64_payload = Vec::new();
            zip64_payload.extend_from_slice(&u64_le(e.data.len() as u64));
            zip64_payload.extend_from_slice(&u64_le(payload.len() as u64));
            let mut extra = e.extra.clone();
            extra.extend_from_slice(&u16_le(EXTRA_ZIP64));
            extra.extend_from_slice(&u16_le(zip64_payload.len() as u16));
            extra.extend_from_slice(&zip64_payload);
            (0xFFFF_FFFFu32, 0xFFFF_FFFFu32, extra)
        } else {
            (payload.len() as u32, e.data.len() as u32, e.extra.clone())
        };

        let offset = locals.len() as u32;
        let mut local = Vec::new();
        local.extend_from_slice(&u32_le(SIG_LOCAL));
        local.extend_from_slice(&u16_le(if e.force_zip64_sentinel { 45 } else { 20 }));
        local.extend_from_slice(&u16_le(e.flags));
        local.extend_from_slice(&u16_le(e.method));
        local.extend_from_slice(&u16_le(0x1234));
        local.extend_from_slice(&u16_le(0x5678));
        if e.use_descriptor {
            local.extend_from_slice(&u32_le(0));
            local.extend_from_slice(&u32_le(0));
            local.extend_from_slice(&u32_le(0));
        } else {
            local.extend_from_slice(&u32_le(crc));
            local.extend_from_slice(&u32_le(comp_field));
            local.extend_from_slice(&u32_le(uncomp_field));
        }
        local.extend_from_slice(&u16_le(e.name.len() as u16));
        local.extend_from_slice(&u16_le(extra.len() as u16));
        local.extend_from_slice(&e.name);
        local.extend_from_slice(&extra);
        local.extend_from_slice(&payload);
        if e.use_descriptor {
            local.extend_from_slice(&u32_le(SIG_DATA_DESCRIPTOR));
            local.extend_from_slice(&u32_le(crc));
            local.extend_from_slice(&u32_le(comp_field));
            local.extend_from_slice(&u32_le(uncomp_field));
        }

        let mut cen = Vec::new();
        cen.extend_from_slice(&u32_le(SIG_CENTRAL));
        cen.extend_from_slice(&u16_le(if e.force_zip64_sentinel { 45 } else { 20 }));
        cen.extend_from_slice(&u16_le(if e.force_zip64_sentinel { 45 } else { 20 }));
        cen.extend_from_slice(&u16_le(e.flags));
        cen.extend_from_slice(&u16_le(e.method));
        cen.extend_from_slice(&u16_le(0x1234));
        cen.extend_from_slice(&u16_le(0x5678));
        cen.extend_from_slice(&u32_le(crc));
        cen.extend_from_slice(&u32_le(comp_field));
        cen.extend_from_slice(&u32_le(uncomp_field));
        cen.extend_from_slice(&u16_le(e.name.len() as u16));
        cen.extend_from_slice(&u16_le(extra.len() as u16));
        cen.extend_from_slice(&u16_le(e.comment.len() as u16));
        cen.extend_from_slice(&u16_le(0));
        cen.extend_from_slice(&u16_le(0));
        cen.extend_from_slice(&u32_le(0o100644 << 16));
        cen.extend_from_slice(&u32_le(offset));
        cen.extend_from_slice(&e.name);
        cen.extend_from_slice(&extra);
        cen.extend_from_slice(&e.comment);

        locals.extend_from_slice(&local);
        central.extend_from_slice(&cen);
    }

    let cd_offset = locals.len() as u32;
    let cd_size = central.len() as u32;
    let count = entries.len().min(usize::from(u16::MAX)) as u16;
    let mut eocd = Vec::new();
    if entries.len() > usize::from(u16::MAX) {
        eocd.extend_from_slice(&u32_le(0x0606_4b50));
        eocd.extend_from_slice(&u64_le(44));
        eocd.extend_from_slice(&u16_le(45));
        eocd.extend_from_slice(&u16_le(45));
        eocd.extend_from_slice(&u32_le(0));
        eocd.extend_from_slice(&u32_le(0));
        eocd.extend_from_slice(&u64_le(entries.len() as u64));
        eocd.extend_from_slice(&u64_le(entries.len() as u64));
        eocd.extend_from_slice(&u64_le(u64::from(cd_size)));
        eocd.extend_from_slice(&u64_le(u64::from(cd_offset)));
        eocd.extend_from_slice(&u32_le(0x0706_4b50));
        eocd.extend_from_slice(&u32_le(0));
        eocd.extend_from_slice(&u64_le(u64::from(cd_offset) + u64::from(cd_size)));
        eocd.extend_from_slice(&u32_le(1));
    }
    eocd.extend_from_slice(&u32_le(SIG_EOCD));
    eocd.extend_from_slice(&u16_le(0));
    eocd.extend_from_slice(&u16_le(0));
    eocd.extend_from_slice(&u16_le(count));
    eocd.extend_from_slice(&u16_le(count));
    eocd.extend_from_slice(&u32_le(cd_size));
    eocd.extend_from_slice(&u32_le(cd_offset));
    eocd.extend_from_slice(&u16_le(archive_comment.len() as u16));
    eocd.extend_from_slice(archive_comment);

    let mut out = locals;
    out.extend_from_slice(&central);
    out.extend_from_slice(&eocd);
    out
}
//#endregion Fixtures

#[test]
fn crc32_known_vector() {
    assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
}

#[test]
fn zip_store_round_trip() {
    let stored = ZipEntryMetadata { compression_method: 0, ..Default::default() };
    let snap = ZipSnapshot {
        schema: STDIO_ZIP_DOCUMENT_SCHEMA.into(),
        entries: vec![ZipEntry { name: "a.txt".into(), data: b"hello".to_vec(), metadata: stored.clone() }, ZipEntry { name: "b/bin.dat".into(), data: vec![0, 1, 2, 3, 255], metadata: stored }],
        comment: String::new(),
        ..Default::default()
    };
    let bytes = encode_zip(&snap).expect("encode store");
    let decoded = decode_zip(&bytes).expect("decode store");
    assert_eq!(decoded, snap);
}

#[test]
fn zip_deflate_round_trip() {
    let snap = ZipSnapshot {
        schema: STDIO_ZIP_DOCUMENT_SCHEMA.into(),
        entries: vec![ZipEntry { name: "poem.txt".into(), data: b"deflate inside zip via stdio.deflate raw".to_vec(), ..Default::default() }],
        comment: String::new(),
        ..Default::default()
    };
    let bytes = encode_zip(&snap).expect("encode deflate");
    let decoded = decode_zip(&bytes).expect("decode deflate");
    assert_eq!(decoded, snap);
}

#[test]
fn codec_round_trip() {
    let snap = ZipSnapshot { schema: STDIO_ZIP_DOCUMENT_SCHEMA.into(), entries: vec![ZipEntry { name: "x".into(), data: b"y".to_vec(), ..Default::default() }], comment: String::new(), ..Default::default() };
    let pack = pack::snapshot::ArtifactPack::encode_pack(&snap);
    let decoded = <ZipSnapshot as pack::snapshot::ArtifactPack>::decode_pack(&pack).expect("decode");
    assert_eq!(decoded, snap);
}

/// 🧪️ Rich synthetic archive: mixed stored+deflate, UTF-8 name, CP437 name, a
/// data-descriptor entry, a ZIP64-sentineled entry, an unrecognized extra field kept
/// verbatim, per-entry + archive comments. Exercises every D2 zip requirement at once.
#[test]
fn decode_rich_synthetic_archive() {
    let raw = build_raw_zip(
        vec![
            RawZipEntry {
                name: b"stored.txt".to_vec(),
                data: b"stored payload, no compression".to_vec(),
                method: 0,
                flags: 0x0800,
                extra: vec![0xFE, 0xCA, 3, 0, 1, 2, 3],
                comment: b"a stored entry".to_vec(),
                use_descriptor: false,
                force_zip64_sentinel: false,
            },
            RawZipEntry {
                name: "café-\u{1F600}.txt".as_bytes().to_vec(),
                data: b"deflate me please, this text should compress reasonably well well well".to_vec(),
                method: 8,
                flags: 0x0800,
                extra: Vec::new(),
                comment: Vec::new(),
                use_descriptor: false,
                force_zip64_sentinel: false,
            },
            RawZipEntry {
                name: vec![0x63, 0x61, 0x66, 0x82, 0x2E, 0x74, 0x78, 0x74],
                data: b"legacy codepage name entry".to_vec(),
                method: 0,
                flags: 0x0000,
                extra: Vec::new(),
                comment: Vec::new(),
                use_descriptor: false,
                force_zip64_sentinel: false,
            },
            RawZipEntry {
                name: b"streamed.bin".to_vec(),
                data: b"data written before its size was known, so a trailing descriptor carries the real crc/sizes".to_vec(),
                method: 8,
                flags: 0x0800 | 0x0008,
                extra: Vec::new(),
                comment: Vec::new(),
                use_descriptor: true,
                force_zip64_sentinel: false,
            },
            RawZipEntry {
                name: b"huge-in-theory.bin".to_vec(),
                data: b"tiny payload but declared via a ZIP64 extra field for test purposes".to_vec(),
                method: 0,
                flags: 0x0800,
                extra: Vec::new(),
                comment: Vec::new(),
                use_descriptor: false,
                force_zip64_sentinel: true,
            },
        ],
        b"archive-level comment",
    );

    let snap = decode_zip(&raw).expect("decode rich synthetic archive");
    assert_eq!(snap.entries.len(), 5);
    assert_eq!(snap.comment, "archive-level comment");

    assert_eq!(
        snap.entries.iter().map(|entry| entry.name.as_str()).collect::<Vec<_>>(),
        vec!["stored.txt", "café-\u{1F600}.txt", "caf\u{00e9}.txt", "streamed.bin", "huge-in-theory.bin"],
        "decoded members preserve the archive's authored physical order"
    );
    let member = |name: &str| snap.entries.iter().find(|entry| entry.name == name).unwrap_or_else(|| panic!("decoded archive has a {name} member")).data.clone();

    assert_eq!(member("stored.txt"), b"stored payload, no compression".to_vec());
    assert_eq!(member("café-\u{1F600}.txt"), b"deflate me please, this text should compress reasonably well well well".to_vec());
    assert_eq!(member("caf\u{00e9}.txt"), b"legacy codepage name entry".to_vec());
    assert_eq!(member("streamed.bin"), b"data written before its size was known, so a trailing descriptor carries the real crc/sizes".to_vec());
    assert_eq!(member("huge-in-theory.bin"), b"tiny payload but declared via a ZIP64 extra field for test purposes".to_vec());
    assert_eq!(decode_zip(&encode_zip(&snap).expect("encode retained rich metadata")).expect("redecode retained rich metadata"), snap);
}

#[test]
fn header_fidelity_fixture_survives_exactly_and_matches_independent_zip_reader() {
    let fixture: serde_json::Value = serde_json::from_str(fixture_text!("../../../🏅️standards/🔖️2.0/🪆️subsets/🧱️base/🚪️io/🧪️tests/🧫️fixtures/🧭️header-fidelity/🔣️.json")).expect("neutral ZIP header fixture");
    let bytes = |at: &serde_json::Value| at.as_array().expect("byte array").iter().map(|value| value.as_u64().expect("byte") as u8).collect::<Vec<_>>();
    let number = |at: &serde_json::Value| at.as_u64().expect("number");
    let directory = &fixture["directory"];
    let unicode = &fixture["unicodeMember"];
    let binary_comment = &fixture["binaryCommentMember"];
    let directory_flags = number(&directory["flags"]) as u16;
    let unicode_flags = number(&unicode["flags"]) as u16;
    let snapshot = ZipSnapshot {
        schema: STDIO_ZIP_DOCUMENT_SCHEMA.into(),
        entries: vec![
            ZipEntry {
                name: directory["name"].as_str().expect("directory name").into(),
                data: Vec::new(),
                metadata: ZipEntryMetadata {
                    compression_method: number(&directory["compressionMethod"]) as u16,
                    local: ZipLocalHeaderMetadata {
                        version_needed: number(&directory["versionNeeded"]) as u16,
                        flags: directory_flags,
                        modified_time: number(&directory["modifiedTime"]) as u16,
                        modified_date: number(&directory["modifiedDate"]) as u16,
                        extra_fields: vec![ZipExtraField { id: number(&directory["localExtraId"]) as u16, data: bytes(&directory["localExtraData"]) }],
                        unicode_path_legacy_name: None,
                    },
                    central: ZipCentralHeaderMetadata {
                        version_made_by: number(&directory["versionMadeBy"]) as u16,
                        version_needed: number(&directory["versionNeeded"]) as u16,
                        flags: directory_flags,
                        modified_time: number(&directory["modifiedTime"]) as u16,
                        modified_date: number(&directory["modifiedDate"]) as u16,
                        extra_fields: vec![ZipExtraField { id: number(&directory["centralExtraId"]) as u16, data: bytes(&directory["centralExtraData"]) }],
                        unicode_path_legacy_name: None,
                        comment: directory["comment"].as_str().expect("directory comment").into(),
                        unicode_comment_legacy: None,
                        internal_attributes: number(&directory["internalAttributes"]) as u16,
                        external_attributes: number(&directory["externalAttributes"]) as u32,
                    },
                    data_descriptor_signature: false,
                },
            },
            ZipEntry {
                name: unicode["name"].as_str().expect("Unicode member name").into(),
                data: bytes(&unicode["data"]),
                metadata: ZipEntryMetadata {
                    compression_method: number(&unicode["compressionMethod"]) as u16,
                    local: ZipLocalHeaderMetadata {
                        version_needed: number(&unicode["versionNeeded"]) as u16,
                        flags: unicode_flags,
                        modified_time: number(&unicode["modifiedTime"]) as u16,
                        modified_date: number(&unicode["modifiedDate"]) as u16,
                        extra_fields: vec![
                            ZipExtraField { id: number(&unicode["localExtraId"]) as u16, data: bytes(&unicode["localExtraData"]) },
                            ZipExtraField { id: EXTRA_UNICODE_PATH, data: Vec::new() },
                        ],
                        unicode_path_legacy_name: Some(bytes(&unicode["legacyName"])),
                    },
                    central: ZipCentralHeaderMetadata {
                        version_made_by: number(&unicode["versionMadeBy"]) as u16,
                        version_needed: number(&unicode["versionNeeded"]) as u16,
                        flags: unicode_flags,
                        modified_time: number(&unicode["modifiedTime"]) as u16,
                        modified_date: number(&unicode["modifiedDate"]) as u16,
                        extra_fields: vec![
                            ZipExtraField { id: number(&unicode["centralExtraId"]) as u16, data: bytes(&unicode["centralExtraData"]) },
                            ZipExtraField { id: EXTRA_UNICODE_PATH, data: Vec::new() },
                            ZipExtraField { id: EXTRA_UNICODE_COMMENT, data: Vec::new() },
                        ],
                        unicode_path_legacy_name: Some(bytes(&unicode["legacyName"])),
                        comment: unicode["comment"].as_str().expect("Unicode member comment").into(),
                        unicode_comment_legacy: Some(bytes(&unicode["legacyComment"])),
                        internal_attributes: number(&unicode["internalAttributes"]) as u16,
                        external_attributes: number(&unicode["externalAttributes"]) as u32,
                    },
                    data_descriptor_signature: unicode["dataDescriptorSignature"].as_bool().expect("descriptor signature"),
                },
            },
            ZipEntry {
                name: binary_comment["name"].as_str().expect("binary-comment member name").into(),
                data: Vec::new(),
                metadata: ZipEntryMetadata {
                    compression_method: number(&binary_comment["compressionMethod"]) as u16,
                    local: ZipLocalHeaderMetadata {
                        version_needed: number(&binary_comment["versionNeeded"]) as u16,
                        flags: number(&binary_comment["flags"]) as u16,
                        modified_time: number(&binary_comment["modifiedTime"]) as u16,
                        modified_date: number(&binary_comment["modifiedDate"]) as u16,
                        ..Default::default()
                    },
                    central: ZipCentralHeaderMetadata {
                        version_made_by: number(&binary_comment["versionMadeBy"]) as u16,
                        version_needed: number(&binary_comment["versionNeeded"]) as u16,
                        flags: number(&binary_comment["flags"]) as u16,
                        modified_time: number(&binary_comment["modifiedTime"]) as u16,
                        modified_date: number(&binary_comment["modifiedDate"]) as u16,
                        comment: binary_comment["comment"].as_str().expect("binary member comment").into(),
                        ..Default::default()
                    },
                    data_descriptor_signature: false,
                },
            },
        ],
        comment: fixture["archiveComment"].as_str().expect("archive comment").into(),
        comment_utf8: fixture["archiveCommentUtf8"].as_bool().expect("archive comment encoding"),
    };

    let encoded = encode_zip(&snapshot).expect("encode complete header state");
    assert_eq!(decode_zip(&encoded).expect("save and reopen complete header state"), snapshot);

    let extra_record = |id: u16, data: Vec<u8>| {
        let mut bytes = Vec::with_capacity(data.len() + 4);
        bytes.extend_from_slice(&id.to_le_bytes());
        bytes.extend_from_slice(&(data.len() as u16).to_le_bytes());
        bytes.extend_from_slice(&data);
        bytes
    };
    let expected_local_directory_extra = extra_record(number(&directory["localExtraId"]) as u16, bytes(&directory["localExtraData"]));
    let mut local_reader = std::io::Cursor::new(&encoded);
    let local_directory = zip::read::read_zipfile_from_stream(&mut local_reader).expect("independent local-header reader").expect("local directory entry");
    assert_eq!(local_directory.name(), directory["name"].as_str().expect("directory name"));
    assert_eq!(local_directory.extra_data(), Some(expected_local_directory_extra.as_slice()));
    drop(local_directory);

    let mut oracle = zip::ZipArchive::new(std::io::Cursor::new(&encoded)).expect("independent ZIP reader");
    assert_eq!(oracle.comment(), &[0x82]);
    let directory_oracle = oracle.by_index(0).expect("directory entry");
    assert_eq!(directory_oracle.name(), "folder/");
    assert!(directory_oracle.is_dir());
    assert_eq!(directory_oracle.compression(), zip::CompressionMethod::Stored);
    assert_eq!(directory_oracle.version_made_by(), (2, 0));
    assert_eq!(directory_oracle.unix_mode(), Some((number(&directory["externalAttributes"]) as u32) >> 16));
    let expected_central_directory_extra = extra_record(number(&directory["centralExtraId"]) as u16, bytes(&directory["centralExtraData"]));
    assert_eq!(directory_oracle.extra_data(), Some(expected_central_directory_extra.as_slice()));
    drop(directory_oracle);
    let mut member_oracle = oracle.by_index(1).expect("Unicode member");
    assert_eq!(member_oracle.name(), "résumé/δ.txt");
    assert_eq!(member_oracle.comment(), "Kommentar 🎒");
    assert_eq!(member_oracle.compression(), zip::CompressionMethod::Deflated);
    let mut oracle_data = Vec::new();
    member_oracle.read_to_end(&mut oracle_data).expect("oracle member payload");
    assert_eq!(oracle_data, snapshot.entries[1].data);
    drop(member_oracle);
    let binary_comment_oracle = oracle.by_index(2).expect("binary-comment member");
    assert_eq!(binary_comment_oracle.comment(), binary_comment["comment"].as_str().expect("binary member comment"));
    let comment_bytes = bytes(&binary_comment["commentBytes"]);
    assert!(encoded.windows(comment_bytes.len()).any(|window| window == comment_bytes), "wire retains the exact NUL/high-byte CP437 comment");

    let mut renamed = snapshot.clone();
    renamed.entries[1].name = "renamed/δ.txt".into();
    let renamed_wire = encode_zip(&renamed).expect("rename regenerates Unicode path extras");
    assert_eq!(decode_zip(&renamed_wire).expect("reopen renamed Unicode member"), renamed);
}

#[test]
fn serialization_validation_refuses_stale_or_unencodable_header_state() {
    let mut entry = ZipEntry { name: "plain.txt".into(), data: Vec::new(), ..Default::default() };
    entry.metadata.local.flags = 0;
    entry.metadata.central.flags = 0;
    entry.name = "λ.txt".into();
    let snapshot = ZipSnapshot { entries: vec![entry.clone()], ..Default::default() };
    assert!(matches!(encode_zip(&snapshot), Err(ZipError::Utf8 { .. })));

    entry.name = "δ.txt".into();
    entry.metadata.local.extra_fields.push(ZipExtraField { id: EXTRA_UNICODE_PATH, data: vec![1] });
    entry.metadata.local.unicode_path_legacy_name = Some(b"plain.txt".to_vec());
    let stale = ZipSnapshot { entries: vec![entry], ..Default::default() };
    assert!(matches!(encode_zip(&stale), Err(ZipError::Malformed(_))));
}

#[test]
fn decode_rejects_unsupported_method() {
    let raw = build_raw_zip(
        vec![RawZipEntry {
            name: b"bzip2.bin".to_vec(),
            data: b"payload never reaches decompression".to_vec(),
            method: 12,
            flags: 0x0800,
            extra: Vec::new(),
            comment: Vec::new(),
            use_descriptor: false,
            force_zip64_sentinel: false,
        }],
        b"",
    );
    let err = decode_zip(&raw).expect_err("method 12 must be rejected, not silently dropped");
    match err {
        ZipError::UnsupportedMethod { method, .. } => assert_eq!(method, 12),
        other => panic!("expected UnsupportedMethod, got {other:?}"),
    }
}

#[test]
fn decode_rejects_crc_mismatch() {
    let mut raw = build_raw_zip(vec![RawZipEntry { name: b"a.txt".to_vec(), data: b"original".to_vec(), method: 0, flags: 0x0800, extra: Vec::new(), comment: Vec::new(), use_descriptor: false, force_zip64_sentinel: false }], b"");
    let payload_offset = 30 + "a.txt".len();
    raw[payload_offset] ^= 0xFF;
    let err = decode_zip(&raw).expect_err("corrupted payload must fail crc check");
    assert!(matches!(err, ZipError::Crc32Mismatch { .. }));
}

#[semio_framework_async_macros::async_test]
async fn deterministic_logical_round_trip() {
    use semio_s_artifact_stdio_zip_opc::schema::mutations::{add_entry, set_archive_comment};
    use semio_s_artifact_stdio_zip_opc::schema::{diff::ZipDiff, mutations::ZipMutation};
    use protocol::{DiffAlgebra, DiffBinary,DiffCodec,DiffText, MutationDiff, OpBinary, OpText};
    use semio_plugin::{io::AnalyzeSource, ArtifactAnalysis, ArtifactComposition, io::ComposeSource};

    let entry = ZipEntry { name: "readme.md".into(), data: b"# hello\nsome content here to compress".to_vec(), ..Default::default() };
    let snap = ZipSnapshot { schema: STDIO_ZIP_DOCUMENT_SCHEMA.into(), entries: vec![entry], comment: "archive comment".into(), ..Default::default() };

    let bytes = encode_zip(&snap).expect("encode full metadata");
    let decoded = decode_zip(&bytes).expect("decode full metadata");
    assert_eq!(decoded.comment, "archive comment");
    let e = &decoded.entries[0];
    assert_eq!(e.name, "readme.md");
    assert_eq!(e.data, snap.entries[0].data);

    let archive_bytes: &[u8] = include_bytes!("../../../🧪️tests/🧫️fixtures/📦️opc.zip");
    let logical = decode_zip(archive_bytes).expect("decode the committed OPC package");
    assert_eq!(logical.entries.len(), 6);

    let dsl = <ZipSnapshot as pack::snapshot::ArtifactDsl>::print_dsl(&logical);
    let from_dsl = <ZipSnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(&dsl).expect("parse logical ZIP DSL");
    assert_eq!(from_dsl, logical);
    let pack = <ZipSnapshot as pack::snapshot::ArtifactPack>::encode_pack(&logical);
    let from_pack = <ZipSnapshot as pack::snapshot::ArtifactPack>::decode_pack(&pack).expect("decode logical ZIP pack");
    assert_eq!(from_pack, logical);

    let self_diff = ZipDiff::default();
    let text_diff = ZipDiff::parse_diff(&self_diff.print_diff()).expect("parse logical ZIP diff");
    assert_eq!(protocol::apply_diff_cold(&text_diff, &logical).unwrap(), logical);
    let binary_diff = ZipDiff::decode_diff(&self_diff.encode_diff().expect("encode logical ZIP diff")).expect("decode logical ZIP diff");
    assert_eq!(protocol::apply_diff_cold(&binary_diff, &logical).unwrap(), logical);

    let operations: Vec<ZipMutation> = std::iter::once(ZipMutation::SetArchiveComment(set_archive_comment::SetArchiveComment { comment: logical.comment.clone(), comment_utf8: logical.comment_utf8 }))
        .chain(logical.entries.iter().map(|entry| ZipMutation::AddEntry(add_entry::AddEntry { entry: entry.clone(), before: None })))
        .collect();
    let mut from_text_op = ZipSnapshot::default();
    let mut from_binary_op = ZipSnapshot::default();
    for operation in &operations {
        let text_op = ZipMutation::parse_op(&operation.print_op()).expect("parse logical ZIP operation");
        semio_s_artifact_stdio_zip_opc::apply_mutation(&mut from_text_op, &text_op);
        let binary_op = ZipMutation::decode_op(&operation.encode_op().expect("encode logical ZIP operation")).expect("decode logical ZIP operation");
        semio_s_artifact_stdio_zip_opc::apply_mutation(&mut from_binary_op, &binary_op);
    }
    assert_eq!(from_text_op, logical);
    assert_eq!(from_binary_op, logical);

    let analysis = semio_s_artifact_stdio_zip_opc::standards::v2_0::subsets::base::io::ZipAnalyzerAnalysis::analyze(&[AnalyzeSource::Binary(archive_bytes)]);
    assert_eq!(analysis.parts.snapshot.as_ref(), Some(&logical));
    let dialect = <semio_s_artifact_stdio_zip_opc::standards::v2_0::subsets::base::io::ZipAnalyzerAnalysis as ArtifactAnalysis>::DIALECT;
    let composition = ZipComposerComposition::compose(&[ComposeSource { dialect, payload: AnalyzeSource::Binary(archive_bytes) }]).expect("compose native OPC ZIP");
    assert_eq!(composition.snapshot, logical);

    for routed in [&from_dsl, &from_pack, &from_text_op, &from_binary_op, &composition.snapshot] {
        assert_eq!(decode_zip(&encode_zip(routed).expect("materialize canonical logical ZIP")).expect("redecode canonical logical ZIP"), logical);
    }

    let opc = semio_s_artifact_stdio_zip_opc::opc::decode_opc(archive_bytes).expect("decode logical OPC package");
    let canonical_opc = semio_s_artifact_stdio_zip_opc::opc::encode_opc(&opc).expect("materialize deterministic OPC package");
    assert_eq!(semio_s_artifact_stdio_zip_opc::opc::decode_opc(&canonical_opc).expect("redecode deterministic OPC package"), opc);
    let mut oracle = zip::ZipArchive::new(std::io::Cursor::new(&canonical_opc)).expect("independent OPC archive reader");
    let mut parts = Vec::new();
    for index in 0..oracle.len() {
        let entry = oracle.by_index(index).expect("independent OPC member");
        if opc.parts.iter().any(|part| part.path == entry.name()) {
            parts.push(entry.name().to_string());
        }
    }
    assert_eq!(parts, opc.parts.iter().map(|part| part.path.clone()).collect::<Vec<_>>());
}

#[test]
fn encode_rejects_would_be_zip64_entry_size() {
    let mut entries = Vec::new();
    for i in 0..=0xFFFFu32 {
        entries.push(ZipEntry { name: format!("f{i}"), data: Vec::new(), ..Default::default() });
    }
    let snap = ZipSnapshot { schema: STDIO_ZIP_DOCUMENT_SCHEMA.into(), entries, comment: String::new(), ..Default::default() };
    let err = encode_zip(&snap).expect_err("more than 0xFFFF entries requires ZIP64");
    assert_eq!(err, ZipError::UnsupportedZip64Write);
}

#[test]
fn sniff_recognizes_real_magic_and_rejects_garbage() {
    let snap = ZipSnapshot { schema: STDIO_ZIP_DOCUMENT_SCHEMA.into(), entries: vec![ZipEntry { name: "a".into(), data: b"b".to_vec(), ..Default::default() }], comment: String::new(), ..Default::default() };
    let real = encode_zip(&snap).expect("encode");
    assert_eq!(sniff_zip_bytes(&real), SniffConfidence::High);

    let empty_archive = encode_zip(&ZipSnapshot { schema: STDIO_ZIP_DOCUMENT_SCHEMA.into(), entries: Vec::new(), comment: String::new(), ..Default::default() }).unwrap();
    assert_eq!(sniff_zip_bytes(&empty_archive), SniffConfidence::High);

    assert_eq!(sniff_zip_bytes(b"not a zip at all, just prose"), SniffConfidence::Low);
    assert_eq!(sniff_zip_bytes(b""), SniffConfidence::Low);
}

#[test]
fn logical_diff_does_not_require_native_comment_encoding(){
    let fixture:serde_json::Value=serde_json::from_str(fixture_text!("../../../🏅️standards/🔖️2.0/🪆️subsets/🧱️base/🧪️tests/🧫️fixtures/🚪️logical-diff-independence/🔣️.json")).unwrap();
    let base=ZipSnapshot{comment_utf8:fixture["before"]["commentUtf8"].as_bool().unwrap(),..ZipSnapshot::default()};
    let diff=semio_s_artifact_stdio_zip_opc::standards::v2_0::subsets::base::schema::diff::ZipDiff{comment:Some(fixture["mutation"]["comment"].as_str().unwrap().into()),..semio_s_artifact_stdio_zip_opc::standards::v2_0::subsets::base::schema::diff::ZipDiff::default()};
    let after=protocol::apply_diff_cold(&diff,&base).expect("logical comment edit must not materialize native ZIP");
    let actual=serde_json::json!({"comment":after.comment,"commentUtf8":after.comment_utf8});
    let mut reference=fixture["before"].clone();reference["comment"]=fixture["mutation"]["comment"].clone();
    assert_eq!(reference,fixture["after"]);assert_eq!(actual,reference);
    assert_eq!(semio_s_artifact_stdio_zip_opc::standards::v2_0::subsets::base::io::encode_zip(&after).is_ok(),fixture["nativeEncode"].as_bool().unwrap());
}

#[test]
fn unsafe_member_paths_are_refused_on_decode_and_encode_and_agree_with_the_independent_reader() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/🛡️unsafe-names/🔣️.json")).expect("neutral unsafe-name fixture");
    for case in fixture["names"].as_array().expect("names") {
        let name = case["name"].as_str().expect("name");
        let safe = case["safe"].as_bool().expect("safe");
        assert_eq!(check_entry_name(name).is_ok(), safe, "{name:?}");
        let snapshot = ZipSnapshot { entries: vec![ZipEntry { name: name.into(), data: b"x".to_vec(), ..Default::default() }], ..Default::default() };
        assert_eq!(encode_zip(&snapshot).is_ok(), safe, "encode {name:?}");
        let raw = build_raw_zip(vec![RawZipEntry { name: name.as_bytes().to_vec(), data: b"x".to_vec(), method: 0, flags: 0x0800, extra: Vec::new(), comment: Vec::new(), use_descriptor: false, force_zip64_sentinel: false }], b"");
        match decode_zip(&raw) {
            Ok(decoded) => assert!(safe && decoded.entries[0].name == name, "decode {name:?}"),
            Err(error) => assert!(!safe && matches!(error, ZipError::UnsafeEntryName { .. }), "decode {name:?}: {error:?}"),
        }
        if safe && !name.ends_with('/') {
            let mut oracle = zip::ZipArchive::new(std::io::Cursor::new(&raw)).expect("independent ZIP reader");
            assert!(oracle.by_index(0).expect("independent member").enclosed_name().is_some(), "independent reader accepts {name:?}");
        }
    }
}

#[test]
fn corrupt_archives_are_refused_without_panicking() {
    let snapshot = ZipSnapshot { entries: vec![ZipEntry { name: "a.txt".into(), data: b"alpha alpha alpha".to_vec(), ..Default::default() }], ..Default::default() };
    let good = encode_zip(&snapshot).expect("encode");
    assert!(decode_zip(&good).is_ok());
    for cut in [0, 1, 4, good.len() / 2, good.len() - 1] {
        assert!(decode_zip(&good[..cut]).is_err(), "truncated at {cut}");
    }
    let mut tail = good.clone();
    let eocd = tail.len() - 22;
    tail[eocd] ^= 0xFF;
    assert!(decode_zip(&tail).is_err());
    let mut body = good.clone();
    body[good.len() / 3] ^= 0xFF;
    assert!(decode_zip(&body).is_err() || decode_zip(&body).map(|decoded| decoded != snapshot).unwrap_or(false));
}
