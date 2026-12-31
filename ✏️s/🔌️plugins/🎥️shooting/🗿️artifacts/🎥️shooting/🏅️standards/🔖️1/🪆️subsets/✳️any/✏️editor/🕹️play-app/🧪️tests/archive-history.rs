//! 📚️ Snapshot and edit references retain original and inverse asset bytes.
use super::*;

fn asset(url: &str) -> crate::ShootingAsset {
    crate::ShootingAsset { id: "asset".into(), name: "fixture".into(), url: url.into(), format: "glb".into(), origin: [0.0; 3], orientation: None, scale: None }
}

#[test]
fn archive_history_hooks_match_neutral_snapshot_and_mutation_vectors() {
    let law: serde_json::Value = serde_json::from_str(include_str!("archive-history.json")).unwrap();
    assert_eq!(law["version"], 1);
    for row in law["cases"].as_array().unwrap() {
        let urls: Vec<&str> = row["urls"].as_array().unwrap().iter().map(|value| value.as_str().unwrap()).collect();
        let mut output = [semio_os_kernel::ByteReference { root: [0; 32], byte_size: 0 }; 8];
        let mut spent = 0u64;
        let mut admit = |amount: u64| { spent = spent.checked_add(amount).unwrap(); spent <= 100_000 };
        let result = match row["kind"].as_str().unwrap() {
            "snapshot" => { let mut snapshot = ShootingSnapshot::default(); for url in &urls { snapshot.assets.push(asset(url)); } <ShootingPlayApp as ArtifactEditor>::snapshot_byte_references(&snapshot, &mut output, &mut admit) }
            "create" => { let mutation = ShootingMutation::CreateAsset(crate::standards::v1::subsets::any::schema::mutations::create_asset::CreateAsset { asset: asset(urls[0]), index: None }); <ShootingPlayApp as ArtifactEditor>::mutation_byte_references(&mutation, &mut output, &mut admit) }
            "change" => { let mutation = ShootingMutation::ChangeAssetUrl(crate::standards::v1::subsets::any::schema::mutations::change_asset_url::ChangeAssetUrl { id: "asset".into(), new_url: urls[0].into() }); <ShootingPlayApp as ArtifactEditor>::mutation_byte_references(&mutation, &mut output, &mut admit) }
            "shot-sources" => { let mutation = ShootingMutation::SetShotSources(crate::standards::v1::subsets::any::schema::mutations::set_shot_sources::SetShotSources { id: "shot".into(), sources: Some(vec![crate::ShootingShotSource { asset_id: urls[0].into(), role: None, opacity: None }]) }); <ShootingPlayApp as ArtifactEditor>::mutation_byte_references(&mutation, &mut output, &mut admit) }
            "delete" => { let mutation = ShootingMutation::DeleteAsset(crate::standards::v1::subsets::any::schema::mutations::delete_asset::DeleteAsset { id: urls[0].into() }); <ShootingPlayApp as ArtifactEditor>::mutation_byte_references(&mutation, &mut output, &mut admit) }
            _ => panic!("unknown fixture kind"),
        };
        assert!(spent > 0, "{}", row["id"]);
        if row["expected"].is_null() { assert!(result.is_none(), "{}", row["id"]); continue; }
        let count = result.unwrap();
        assert_eq!(count, row["expected"].as_array().unwrap().len());
        let mut actual: Vec<_> = output[..count].iter().map(|reference| semio_os_kernel::StoredReference::line(&[(*reference).into()]).unwrap()).collect();
        actual.sort(); actual.dedup();
        let expected: Vec<_> = row["expected"].as_array().unwrap().iter().map(|value| value.as_str().unwrap().to_string()).collect();
        assert_eq!(actual, expected, "{}", row["id"]);
    }
}

#[test]
fn archive_history_hooks_refuse_denied_work_and_small_output() {
    let url = "semio-blob:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa:3b";
    let mutation = ShootingMutation::CreateAsset(crate::standards::v1::subsets::any::schema::mutations::create_asset::CreateAsset { asset: asset(url), index: None });
    let sentinel = semio_os_kernel::ByteReference { root: [7; 32], byte_size: 7 };
    let mut output = [sentinel; 1];
    assert!(<ShootingPlayApp as ArtifactEditor>::mutation_byte_references(&mutation, &mut output, &mut |_| false).is_none());
    assert_eq!(output[0], sentinel);
    let mut budget = 2u64;
    assert!(<ShootingPlayApp as ArtifactEditor>::mutation_byte_references(&mutation, &mut output, &mut |work| { if work > budget { false } else { budget -= work; true } }).is_none());
    assert_eq!(output[0], sentinel);
    assert!(<ShootingPlayApp as ArtifactEditor>::mutation_byte_references(&mutation, &mut [], &mut |_| true).is_none());
}
