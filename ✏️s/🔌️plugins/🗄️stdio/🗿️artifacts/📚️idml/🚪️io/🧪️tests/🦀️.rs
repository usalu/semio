//! 🧪️ A package file through the registered carrier routes, read back by independent ZIP and XML readers, and hostile bytes.
use semio_framework_artifact_reference::{ArtifactDialect, Dialect};
use semio_framework_test_original_snapshot_owners::{io_run, with_original_native};
use semio_os_kernel::io::io_mechanism::{io_identify, io_register, io_route};
use semio_os_kernel::io::io_schema::{Confidence, IoPayload, CARRIER_BINARY};
use semio_os_kernel::sqlite_snapshot::SqliteDatabaseLimits;
use semio_s_artifact_stdio_idml::io::carrier::{io_entries, sniff_package, IDML_DIALECT};
use semio_s_artifact_stdio_idml::{IdmlPackage, IdmlSnapshot, MAX_PACKAGE_BYTES};
use std::io::{Cursor, Read, Write};

const EXAMPLE: &[u8] = include_bytes!("../../📚️examples/🎬️demo/🖼️assets/🧪️example/📚️.idml");

fn members(bytes: &[u8]) -> Vec<(String, Vec<u8>)> {
    let mut archive = zip::ZipArchive::new(Cursor::new(bytes)).expect("independent ZIP reader");
    (0..archive.len())
        .map(|index| {
            let mut file = archive.by_index(index).expect("member");
            let mut data = Vec::new();
            file.read_to_end(&mut data).expect("member bytes");
            (file.name().to_string(), data)
        })
        .collect()
}

fn package(parts: &[(&str, Vec<u8>)]) -> Vec<u8> {
    let mut writer = zip::ZipWriter::new(Cursor::new(Vec::new()));
    for (index, (name, data)) in parts.iter().enumerate() {
        let method = if index == 0 { zip::CompressionMethod::Stored } else { zip::CompressionMethod::Deflated };
        writer.start_file(*name, zip::write::SimpleFileOptions::default().compression_method(method)).unwrap();
        writer.write_all(data).unwrap();
    }
    writer.finish().unwrap().into_inner()
}

fn dialect(dialect: Dialect) -> serde_json::Value {
    serde_json::json!({"artifactKind": dialect.artifact_kind, "standard": dialect.standard.0, "subset": dialect.subset.0})
}

#[semio_framework_async_macros::async_test]
async fn registered_routes_carry_a_package_file_both_ways() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/📇️descriptor-parity.json")).unwrap();
    let described: Vec<_> = io_entries().iter().map(|entry| serde_json::json!({"from": dialect(entry.from), "into": dialect(entry.into), "fidelity": format!("{:?}", entry.fidelity).to_lowercase(), "sniffs": entry.sniff.is_some()})).collect();
    assert_eq!(serde_json::Value::Array(described), fixture["entries"]);
    io_register(io_entries()).unwrap();
    let carrier = ArtifactDialect::from(CARRIER_BINARY);
    let native = ArtifactDialect::from(IDML_DIALECT);
    let source = IoPayload::Binary(EXAMPLE.to_vec());
    assert_eq!(io_identify(&source).await.first(), Some(&(native.clone(), Confidence::High)));
    let import = io_route(&carrier, &native, 1).await.unwrap().value;
    let packed = io_run(&import, source, SqliteDatabaseLimits::default(), &mut |_| true).await.unwrap().value;
    let IoPayload::Binary(pack) = &packed else { panic!("native pack") };
    let snapshot = <IdmlSnapshot as pack::snapshot::ArtifactPack>::decode_pack(pack).unwrap();
    assert_eq!(snapshot, IdmlSnapshot::from_package(IdmlPackage::decode(EXAMPLE).unwrap()));
    let export = io_route(&native, &carrier, 1).await.unwrap().value;
    let IoPayload::Binary(written) = io_run(&export, packed, SqliteDatabaseLimits::default(), &mut |_| true).await.unwrap().value else { panic!("package bytes") };
    let expected = members(EXAMPLE);
    assert_eq!(members(&written), expected);
    assert_eq!(snapshot.parts.iter().map(|part| (part.path.clone(), part.bytes.clone())).collect::<Vec<_>>(), expected);
    for (name, data) in expected.iter().filter(|(name, _)| name.ends_with(".xml")) {
        roxmltree::Document::parse(std::str::from_utf8(data).unwrap()).unwrap_or_else(|error| panic!("{name}: {error}"));
    }
    let designmap = &expected.iter().find(|(name, _)| name == "designmap.xml").unwrap().1;
    assert_eq!(roxmltree::Document::parse(std::str::from_utf8(designmap).unwrap()).unwrap().root_element().attribute("DOMVersion"), Some(snapshot.dom_version.as_str()));
    assert_eq!(IdmlSnapshot::from_package(IdmlPackage::decode(&written).unwrap()), snapshot);
}

#[test]
fn foreign_truncated_and_oversized_bytes_are_refused() {
    let entry = &io_entries()[0];
    let run = |bytes: Vec<u8>| with_original_native(|control| (entry.run)(&IoPayload::Binary(bytes), control));
    let plain = package(&[("hello.txt", b"hello".to_vec())]);
    assert_eq!(sniff_package(&plain), Confidence::None);
    assert!(run(plain).is_err());
    for end in [0, 4, 37, EXAMPLE.len() / 2, EXAMPLE.len() - 1] {
        assert!(run(EXAMPLE[..end].to_vec()).is_err(), "{end}");
    }
    assert!(run(vec![0; MAX_PACKAGE_BYTES + 1]).is_err());
    let mut parts = vec![("mimetype", semio_s_artifact_stdio_idml::PACKAGE_MIME.as_bytes().to_vec())];
    parts.push(("zeros.bin", vec![0; MAX_PACKAGE_BYTES + 1]));
    let bomb = package(&parts);
    assert!(bomb.len() < MAX_PACKAGE_BYTES);
    assert_eq!(IdmlPackage::decode(&bomb).unwrap_err(), "stdio.idml.byte-limit");
}
