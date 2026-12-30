#[test]
fn original_surface_projection_denies_unfunded_and_rejects_replaced_sources() {
    type Original = semio_s_artifact_energy_model_native_mutations_lifecycle::plane::CompoundGeometryValidation<crate::snapshot::state::StateSurface, CompoundPlane>;
    let mut document = fixture();
    document["model"]["doors"] = serde_json::json!([]);
    document["model"]["air_system_designs"] = serde_json::json!([]);
    let original = source(receive::<EnergyModelSnapshot>(&document));
    let other = source(receive::<EnergyModelSnapshot>(&document));
    let (demand, work) = Original::projection_quote(original.borrow(), 0).unwrap();
    let denied = Original::project_original(original.borrow(), 0, 0, grant(demand));
    assert_eq!(denied.work, 0);
    assert!(denied.result.unwrap().is_none());
    let denied = Original::project_original(original.borrow(), 0, work, semio_framework_value::RetainedCloneGrant::default());
    assert_eq!(denied.work, 0);
    assert!(denied.result.unwrap().is_none());
    let paid = Original::project_original(original.borrow(), 0, work, grant(demand));
    assert_eq!(paid.work, u128::from(work));
    let (surface, progress) = paid.result.unwrap().unwrap();
    assert_eq!(progress.copied_bytes, demand.copy_bytes);
    let proof = Original::new_original();
    assert!(proof.quote(surface, original.borrow(), 4096).is_ok());
    assert!(proof.quote(surface, other.borrow(), 4096).is_err());
}

