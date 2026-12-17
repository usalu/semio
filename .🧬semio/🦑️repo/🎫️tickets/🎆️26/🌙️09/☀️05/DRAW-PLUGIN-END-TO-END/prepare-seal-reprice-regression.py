from pathlib import Path

root = Path("🧰️framework/🔨️modules/🖱️ui/🧬️contract/📃️document/🎟️assembly/🧪️tests")
target = root / "🎟️assembly/🦀️.rs"
fixture = root / "🧫️fixtures/⚖️seal-reprice.json"
raw = target.read_bytes()
eol = "\r\n" if b"\r\n" in raw else "\n"
original = raw.decode("utf-8").replace("\r\n", "\n")
assert "fn retained_document_seal_reprice_boundaries" not in original
assert not fixture.exists()
test = r'''
#[test]
fn retained_document_seal_reprice_boundaries() {
    let _gate = crate::arena_test_gate();
    let data: serde_json::Value = serde_json::from_str(fixture_text!("../../../../📃️document/🎟️assembly/🧪️tests/🧫️fixtures/⚖️seal-reprice.json")).unwrap();
    let mut owner = open();
    place(&mut owner, &mut Some(arena_testkit::leaf_record(41, "root")));
    let original = owner.resident_limits().unwrap();
    let before = UiResidentPermit::snapshot().unwrap();
    let probe = owner.reprice_resident(UiResidentLimits { items: 1, bytes: 0 }, 1, 32768).unwrap_err();
    let (minimum_items, minimum_bytes) = match probe.kind {
        UiDocumentAssemblyErrorKind::ResidentQuote { minimum_items, minimum_bytes, .. } => (minimum_items, minimum_bytes),
        other => panic!("expected a minimum-byte quote refusal, got {other:?}"),
    };
    assert_eq!(minimum_items, 1);
    let delta = |name: &str| data[name].as_i64().unwrap();
    let below_items = minimum_items.checked_add_signed(delta("minimumItemDelta") as isize).unwrap();
    let below_bytes = minimum_bytes.checked_add_signed(delta("minimumByteDelta") as isize).unwrap();
    let quote_items = owner.reprice_resident(UiResidentLimits { items: below_items, bytes: minimum_bytes }, 1, 32768).unwrap_err();
    let quote_bytes = owner.reprice_resident(UiResidentLimits { items: minimum_items, bytes: below_bytes }, 1, 32768).unwrap_err();
    assert!(matches!(quote_items.kind, UiDocumentAssemblyErrorKind::ResidentQuote { items, bytes, minimum_items: mi, minimum_bytes: mb } if items == below_items && bytes == minimum_bytes && mi == minimum_items && mb == minimum_bytes));
    assert!(matches!(quote_bytes.kind, UiDocumentAssemblyErrorKind::ResidentQuote { items, bytes, minimum_items: mi, minimum_bytes: mb } if items == minimum_items && bytes == below_bytes && mi == minimum_items && mb == minimum_bytes));
    assert_eq!(owner.resident_limits().unwrap(), original);
    assert_eq!(UiResidentPermit::snapshot().unwrap(), before);
    let excess_items = UI_RESIDENT_SURFACE_ITEMS.checked_add_signed(delta("surfaceItemDelta") as isize).unwrap();
    let excess_bytes = UI_RESIDENT_SURFACE_BYTES.checked_add_signed(delta("surfaceByteDelta") as isize).unwrap();
    let bad_items = owner.reprice_resident(UiResidentLimits { items: excess_items, bytes: minimum_bytes }, 1, 32768).unwrap_err();
    let bad_bytes = owner.reprice_resident(UiResidentLimits { items: minimum_items, bytes: excess_bytes }, 1, 32768).unwrap_err();
    assert!(matches!(bad_items.kind, UiDocumentAssemblyErrorKind::ResidentReprice { cause: UiResidentFault::InvalidLimits, items, bytes, .. } if items == excess_items && bytes == minimum_bytes));
    assert!(matches!(bad_bytes.kind, UiDocumentAssemblyErrorKind::ResidentReprice { cause: UiResidentFault::InvalidLimits, items, bytes, .. } if items == minimum_items && bytes == excess_bytes));
    assert_eq!(UiResidentPermit::snapshot().unwrap(), before);
    assert!(owner.reprice_resident(UiResidentLimits { items: minimum_items, bytes: minimum_bytes }, 1, 32768).unwrap().complete);
    let mut remaining = UI_RESIDENT_AGGREGATE_BYTES - UiResidentPermit::snapshot().unwrap().bytes;
    let mut fillers = Vec::new();
    while remaining > 0 {
        let bytes = remaining.min(UI_RESIDENT_SURFACE_BYTES);
        let mut filler = None;
        assert!(UiResidentPermit::try_reserve(UiResidentLimits { items: 1, bytes }, &mut filler, 32768).unwrap());
        fillers.push(filler.unwrap());
        remaining -= bytes;
    }
    let full = UiResidentPermit::snapshot().unwrap();
    assert_eq!(full.bytes, UI_RESIDENT_AGGREGATE_BYTES);
    let requested = minimum_bytes.checked_add_signed(delta("aggregateByteDelta") as isize).unwrap();
    assert!(requested <= UI_RESIDENT_SURFACE_BYTES);
    let refused = owner.reprice_resident(UiResidentLimits { items: minimum_items, bytes: requested }, 1, 32768).unwrap_err();
    assert!(matches!(refused.kind, UiDocumentAssemblyErrorKind::ResidentReprice { cause: UiResidentFault::Capacity, bytes, .. } if bytes == requested));
    assert_eq!(owner.resident_limits().unwrap(), UiResidentLimits { items: minimum_items, bytes: minimum_bytes });
    assert_eq!(UiResidentPermit::snapshot().unwrap(), full);
    for filler in &mut fillers { assert!(filler.close_step(1).unwrap().complete); }
    for _ in 0..100000 {
        if owner.close_step(1, 32768).unwrap().complete { break; }
    }
    assert!(owner.terminal_is_empty());
}
'''
assert target.read_bytes() == raw
fixture.write_text(Path(__file__).with_name("seal-reprice-cases.json").read_text())
target.write_bytes((original + test).replace("\n", eol).encode("utf-8"))
print(target, fixture)
