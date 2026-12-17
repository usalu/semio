//! 🧪️ Paged original member genesis capture.

#[test]
fn large_genesis_preserves_bytes_under_bounded_page_grants() {
    use super::*;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("member-genesis-pages.json")).unwrap();
    let number = |name: &str| fixture[name].as_u64().unwrap() as usize;
    let input: Vec<u8> = (0..number("length")).map(|i| (i % number("modulus")) as u8).collect();
    let mut pages = semio_os_vcs::io::binary::genesis::ArtifactGenesisPackPages::default();
    let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: number("maxCopyBytes"), maximum_capacity_bytes: number("maxCapacityBytes"), maximum_release_bytes: number("maxReleaseBytes"), maximum_depth: number("maxDepth") };
    let denied = RetainedCloneGrant { maximum_capacity_bytes: 0, ..grant };
    assert_eq!(admit_genesis_page(&mut pages, denied).unwrap(), RetainedCloneProgress::default());
    assert_eq!(pages.len(), 0);
    while pages.len() < input.len() {
        let progress = admit_genesis_page(&mut pages, grant).unwrap();
        assert!(progress.retained_capacity_bytes <= grant.maximum_capacity_bytes);
        assert!(pages.cold_free_slots() > 0 || progress.copied_items > 0);
        if pages.cold_free_slots() > 0 { let offset = pages.len(); pages.cold_push_slice(&input[offset..]); }
    }
    assert!(pages.iter().eq(input.iter().copied()));
    assert_eq!(semio_framework_hash::hash(&pages.to_vec_owner()).as_bytes(), blake3::hash(&input).as_bytes());
    loop {
        let progress = pages.cold_retire_page(grant.maximum_release_bytes).unwrap();
        assert!(progress.released_bytes <= grant.maximum_release_bytes);
        assert!(progress.needs_release.is_none());
        if progress.terminal { break; }
    }
}
