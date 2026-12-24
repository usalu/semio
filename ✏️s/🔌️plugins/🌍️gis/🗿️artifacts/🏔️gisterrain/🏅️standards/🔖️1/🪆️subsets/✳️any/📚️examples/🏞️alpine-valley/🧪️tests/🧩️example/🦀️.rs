#[semio_framework_async_macros::async_test]
async fn bundled_example_parses_within_the_grid_limit_and_infers_a_surface() {
    let text = super::source().document_json();
    assert!(text.len() < 64 * 1024);
    let snapshot = <crate::GisTerrainSnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(&text).expect("alpine-valley example parses");
    let source = snapshot.elevation_source.as_ref().expect("example owns elevation source");
    assert!(source.is_valid());
    assert_eq!(source.dimensions(), Some((49, 49)));
    let overlays = snapshot.imported_map.as_ref().expect("example owns overlays");
    assert_eq!((overlays.positions.len(), overlays.routes.len(), overlays.regions.len()), (2, 1, 1));
    let [west, south, east, north] = source.bounds;
    assert!(overlays.coordinates().all(|(lon, lat)| (west..=east).contains(&lon) && (south..=north).contains(&lat)));
    let relief = crate::gis_terrain_mesh_from_snapshot(&snapshot).expect("Lauterbrunnen terrain surface");
    let positions = &relief.meshes[0].primitives[0].positions;
    assert!(positions.iter().any(|position| position.z != positions[0].z));
}
