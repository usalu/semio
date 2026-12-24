use semio_s_artifact_stdio_contract::carrier::laws;

const IFC4: &[u8] = include_bytes!("../../🏅️standards/4️⃣4/🪆️subsets/✳️any/📚️examples/🎬️demo/🖼️assets/🧪️example/🏗️.ifc");
const IFC4X3: &[u8] = include_bytes!("../../🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/🧪️tests/structural.ifc");
const IFC2X3: &[u8] = include_bytes!("../../🏅️standards/🔖️2x3/🪆️subsets/🧱️base/📚️examples/🎬️demo/🖼️assets/🧪️example/🏗️.ifc");

/// 🔮️ An independent count of the instance rows.
fn instances(bytes: &[u8]) -> usize {
    std::str::from_utf8(bytes).unwrap().split(';').filter(|statement| statement.trim_start().starts_with('#')).count()
}

#[test]
fn real_ifc_files_of_three_schemas_travel_through_their_carrier_edges() {
    for (written, sample) in [
        (laws::round_trip::<crate::Ifc4Carrier>(IFC4, &[0, 13, IFC4.len() / 2, IFC4.len() - 5]), IFC4),
        (laws::round_trip::<crate::Ifc4x3Carrier>(IFC4X3, &[0, 13, IFC4X3.len() / 2, IFC4X3.len() - 5]), IFC4X3),
        (laws::round_trip::<crate::Ifc2x3Carrier>(IFC2X3, &[0, 13, IFC2X3.len() / 2, IFC2X3.len() - 5]), IFC2X3),
    ] {
        assert_eq!(instances(&written), instances(sample));
    }
}

#[test]
fn the_exchange_rows_include_the_bim_and_fem_domains() {
    let kinds: Vec<&str> = semio_s_artifact_stdio_ifc_4x3::native_exchange::io_entries().iter().flat_map(|entry| [entry.from.artifact_kind, entry.into.artifact_kind]).collect();
    assert!(kinds.contains(&"s.bim.model") && kinds.contains(&"s.fem.fem3d"));
}
