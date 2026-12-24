use super::*;

#[test]
fn every_hop_starts_or_ends_at_the_native_dialect() {
    assert!(entries().iter().all(|entry| (entry.from == NATIVE) != (entry.into == NATIVE)));
}

#[test]
fn every_foreign_dialect_is_exported() {
    for foreign in [JSON, TXT, ZIP, IDF, EPJSON, MODEL, MESH, BREP, TABLE] {
        assert!(entries().iter().any(|entry| entry.from == NATIVE && entry.into == foreign), "{}", foreign.artifact_kind);
    }
}
