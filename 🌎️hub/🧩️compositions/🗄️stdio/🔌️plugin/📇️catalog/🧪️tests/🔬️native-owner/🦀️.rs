#[test]
fn every_authored_factory_has_one_exact_owner_projection() {
    let claims = super::selected_native_factory_owners();
    let mut actual = std::collections::BTreeSet::new();
    for owner in super::native_codec_owner_ids() {
        let expected = claims.iter().filter(|(_, selected)| *selected == owner).map(|(factory, _)| *factory).collect::<std::collections::BTreeSet<_>>();
        let receipts = super::native_codec_factory_receipts_for_owner(owner).unwrap();
        let observed = receipts.iter().map(|receipt| receipt.factory_id.as_str()).collect::<std::collections::BTreeSet<_>>();
        assert_eq!(observed, expected);
        assert!(observed.into_iter().all(|factory| actual.insert(factory.to_owned())));
    }
    assert_eq!(actual.len(), claims.len());
}

#[test]
fn video_native_receipts_are_disjoint_from_stdio() {
    let video = super::live_native_codec_factory_receipts_for_owner("stdio-video").unwrap();
    let stdio = super::live_native_codec_factory_receipts_for_owner("stdio").unwrap();
    assert_eq!(video.iter().map(|receipt| receipt.factory_id.as_str()).collect::<std::collections::BTreeSet<_>>(), ["stdio.native.avi.v1", "stdio.native.mp4.v1"].into_iter().collect());
    assert!(video.iter().all(|receipt| receipt.plugin_id == "stdio-video" && receipt.package_id == "semio:stdio-video"));
    assert!(stdio.iter().all(|receipt| !video.iter().any(|other| other.factory_id == receipt.factory_id)));
    assert!(!stdio.iter().any(|receipt| receipt.factory_id == "stdio.native.avi.v1" || receipt.factory_id == "stdio.native.mp4.v1"));
    assert_eq!(super::native_codec_factory_receipts_for_owner("stdio").unwrap().len(), stdio.len());
    assert_eq!(super::native_codec_factory_receipts_for_owner("stdio-video").unwrap().len(), video.len());
    assert!(super::live_native_codec_factory_receipts_for_owner("unknown").is_err());
}

#[test]
fn video_catalog_commitment_and_kinds_are_exact() {
    let catalog = super::expected_hosted_artifact_catalog_contribution("stdio-video").unwrap();
    assert!(super::validate_native_artifact_catalog_contributions_for_owner("stdio-video", &[catalog.clone()]).is_ok());
    assert!(super::validate_native_artifact_catalog_contributions_for_owner("stdio-video", &[]).is_err());
    assert!(super::validate_native_artifact_catalog_contributions_for_owner("stdio-video", &[catalog.clone(), catalog]).is_err());
    let kinds = super::native_codec_artifact_kinds_for_owner("stdio-video").unwrap();
    assert_eq!(kinds.len(), 2);
    assert!(super::validate_native_codec_artifact_kinds_for_owner("stdio-video", &kinds).is_ok());
    assert!(super::validate_native_codec_artifact_kinds_for_owner("stdio-video", &kinds[..1]).is_err());
}

#[test]
fn multi_standard_factories_publish_one_logical_kind() {
    for (owner, id) in [("stdio-image", "s.stdio.gif"), ("stdio-pdf", "s.stdio.pdf")] {
        let receipts = super::native_codec_factory_receipts_for_owner(owner).unwrap();
        assert_eq!(receipts.iter().filter(|receipt| receipt.artifact_kind == id).count(), 2);
        let mut kinds = super::native_codec_artifact_kinds_for_owner(owner).unwrap();
        assert_eq!(kinds.iter().filter(|kind| kind.id == id).count(), 1);
        super::validate_native_codec_artifact_kinds_for_owner(owner, &kinds).unwrap();
        let repeated = kinds.iter().find(|kind| kind.id == id).unwrap().clone();
        kinds.push(repeated);
        assert!(super::validate_native_codec_artifact_kinds_for_owner(owner, &kinds).is_err());
    }
}
