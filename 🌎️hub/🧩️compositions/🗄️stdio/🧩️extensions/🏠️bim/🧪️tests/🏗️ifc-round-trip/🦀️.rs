//! 🏗️ The IFC4 exchange codec the `stdio-bim` composition hosts round-trips the committed official buildingSMART samples: the entity counts match the sample contract and the regenerated graph is stable.
//! [official samples](../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/4️⃣4/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🏛️official/🔣️.json)

use semio_s_artifact_stdio_ifc_4::standards::v4::subsets::any::io::{decode_ifc4_document, encode_ifc4_document};

/// 📜️ The sample contract: file, byte size and entity count of every committed official sample.
const CONTRACT: &str = include_str!("../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/4️⃣4/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🏛️official/🔣️.json");

/// 🧱️ The committed sample bytes by file name.
fn sample(name: &str) -> &'static [u8] {
    match name {
        "tessellation-with-individual-colors.ifc" => include_bytes!("../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/4️⃣4/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🏛️official/tessellation-with-individual-colors.ifc"),
        "column-straight-rectangle-tessellation.ifc" => include_bytes!("../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/4️⃣4/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🏛️official/column-straight-rectangle-tessellation.ifc"),
        "polygonal-face-tessellation.ifc" => include_bytes!("../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/4️⃣4/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🏛️official/polygonal-face-tessellation.ifc"),
        other => panic!("sample {other} is not committed"),
    }
}

#[test]
fn the_official_ifc4_samples_import_and_export_with_the_contract_entity_counts() {
    let contract: serde_json::Value = serde_json::from_str(CONTRACT).expect("official sample contract");
    let samples = contract["samples"].as_array().expect("sample rows");
    assert!(!samples.is_empty(), "the sample contract lists samples");
    for row in samples {
        let name = row["file"].as_str().expect("sample file");
        let bytes = sample(name);
        assert_eq!(bytes.len() as u64, row["bytes"].as_u64().expect("sample bytes"), "{name}: committed size");
        let imported = decode_ifc4_document(bytes).unwrap_or_else(|error| panic!("{name}: {error}"));
        assert_eq!(imported.instances.len() as u64, row["entityCount"].as_u64().expect("sample entity count"), "{name}: entity count");
        let exported = encode_ifc4_document(&imported).unwrap_or_else(|error| panic!("{name}: {error}"));
        let reimported = decode_ifc4_document(&exported).unwrap_or_else(|error| panic!("{name}: {error}"));
        assert_eq!(reimported, imported, "{name}: the regenerated graph equals the imported graph");
        assert_eq!(encode_ifc4_document(&reimported).expect("second export"), exported, "{name}: the export is stable");
    }
}

#[test]
fn the_ifc4_codec_refuses_an_ifc2x3_file() {
    let text = String::from_utf8(sample("polygonal-face-tessellation.ifc").to_vec()).expect("utf-8 sample");
    assert!(text.contains("'IFC4'"), "the sample declares IFC4");
    assert!(decode_ifc4_document(text.replace("'IFC4'", "'IFC2X3'").as_bytes()).is_err(), "an IFC2X3 declaration is refused");
}
