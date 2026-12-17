from pathlib import Path

target = Path("🧰️framework/🔨️modules/🖱️ui/🧠️runtime/🧪️tests/🔬️cursor-unit/🦀️.rs")
fixture = target.with_name("seal-double-count.json")
original_bytes = target.read_bytes()
newline = "\r\n" if b"\r\n" in original_bytes else "\n"
original = original_bytes.decode().replace("\r\n", "\n")
assert "fn seal_quote_counts_assembly_pages_once" not in original
assert not fixture.exists()
test = r'''
#[test]
fn seal_quote_counts_assembly_pages_once() {
    let _guard = registry_guard();
    let data: serde_json::Value = serde_json::from_str(include_str!("seal-double-count.json")).unwrap();
    assert_eq!(data["ceiling"].as_u64().unwrap() as usize, ui_contract::UI_RESIDENT_SURFACE_BYTES);
    assert_eq!(data["expectedQuote"].as_u64().unwrap(), data["ceiling"].as_u64().unwrap());
    assert!(data["oldQuote"].as_u64().unwrap() > data["ceiling"].as_u64().unwrap());
    let current = SurfaceShadow::from_text("s");
    let mut cursor = SurfaceReconcileCursor::new(tree(container("root", vec![leaf("child")])), &current);
    let (mut candidate, patch) = loop {
        match cursor.step(&current) {
            SurfaceReconcileStep::Yield { .. } => {}
            SurfaceReconcileStep::Complete { shadow, patch } => break (shadow, patch),
            SurfaceReconcileStep::Fault(fault) => panic!("fixture reconcile failed: {fault:?}"),
        }
    };
    let allocated = candidate.assembly.allocated_bytes().unwrap();
    let mut usage = cursor.usage();
    assert!(allocated > 0 && usage.bytes >= allocated);
    let fixed = std::mem::size_of_val(candidate.ordinals.entries.entries.as_ref())
        + std::mem::size_of_val(candidate.key_index.entries.entries.as_ref())
        + ui_contract::UiDocumentAssembly::required_open_bytes();
    let edge_usage = ui_contract::UI_RESIDENT_SURFACE_BYTES.checked_sub(fixed).unwrap();
    assert!(edge_usage >= usage.bytes && edge_usage >= allocated);
    usage.bytes = edge_usage;
    let mut output = None;
    let price = candidate.seal_step(0, usage, &mut output, false);
    let charged = candidate.assembly.resident_limits().unwrap().bytes;
    assert!(usage.bytes + fixed + allocated > ui_contract::UI_RESIDENT_SURFACE_BYTES);
    while !candidate.retire_one(&mut None::<()>, |_| {}) {}
    while !cursor.retire_one() {}
    drop(patch);
    assert!(matches!(price, Ok(false)), "seal could not reprice at the exact ceiling: {price:?}");
    assert_eq!(charged, ui_contract::UI_RESIDENT_SURFACE_BYTES);
}
'''
assert target.read_bytes() == original_bytes
fixture.write_text(Path(__file__).with_name("seal-double-count-cases.json").read_text())
target.write_bytes((original + test).replace("\n", newline).encode())
print(target)
