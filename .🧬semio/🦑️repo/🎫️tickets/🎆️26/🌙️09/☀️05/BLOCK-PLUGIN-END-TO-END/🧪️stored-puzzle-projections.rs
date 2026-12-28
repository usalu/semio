extern crate self as semio_s_artifact_block_3d_model;
extern crate self as semio_s_artifact_block_5d_model;

#[derive(Default)]
pub struct Kind {
    id: String,
    name: String,
    label: String,
    description: String,
    icon: Option<String>,
    unit: Option<String>,
    variant: Option<String>,
    color: String,
    default_cable_kind: String,
    default_rope_kind: String,
}

#[derive(Default)]
struct Attribute {
    key: String,
    value: String,
    definition: Option<String>,
}

#[derive(Default)]
struct Author {
    id: String,
    name: String,
    email: Option<String>,
}

#[derive(Default)]
struct Rule {
    id: String,
    source: String,
    target: String,
    bidirectional: bool,
}

#[derive(Default)]
struct Representation {
    id: String,
    name: String,
    mesh_url: Option<String>,
    tags: Vec<String>,
    lod: Option<String>,
    description: String,
    attributes: Vec<Attribute>,
}

struct Vortex {
    id: String,
    label: Option<String>,
    vortex_kind: String,
    position: [f64; 3],
    direction: [f64; 3],
    radius: f64,
}

struct Grip {
    id: String,
    grip_kind: String,
    angle: f64,
    radius_2d: f64,
    position: [f64; 3],
    direction: [f64; 3],
    radius_3d: f64,
}

#[derive(Default)]
struct Planar {
    shape: Option<String>,
    color: Option<String>,
    icon_kind: Option<String>,
    radius: Option<f64>,
    width: Option<f64>,
    height: Option<f64>,
}

#[derive(Default)]
struct Spatial {
    orientation: Option<[f64; 4]>,
    scale: Option<[f64; 3]>,
}

#[derive(Default)]
pub struct Block3dSnapshot {
    object_kind: Kind,
    representations: Vec<Representation>,
    vortices: Vec<Vortex>,
    attributes: Vec<Attribute>,
    authors: Vec<Author>,
    compatibility: Vec<Rule>,
}

pub fn vortex_kinds_of(_: &Block3dSnapshot) -> &[Kind] { &[] }

#[derive(Default)]
pub struct Block5dSnapshot {
    schema: String,
    meta: Kind,
    part_kind: Kind,
    part_2d: Planar,
    part_3d: Spatial,
    representations: Vec<Representation>,
    grips: Vec<Grip>,
    grip_kinds: Vec<Kind>,
    attributes: Vec<Attribute>,
    authors: Vec<Author>,
    compatibility: Vec<Rule>,
}

impl Block5dSnapshot {
    fn source_preview(&self) -> Option<([f64; 3], [f64; 3])> { None }
}

fn check_stored_projections(mesh: &[u8], output: &std::path::Path) {
    let source = format!("semio-blob:{}:{}b", "a".repeat(64), mesh.len());
    let rows = || vec![
        Representation { id: "empty".into(), name: "First".into(), ..Default::default() },
        Representation { id: "stored".into(), name: "Stored".into(), mesh_url: Some(source.clone()), ..Default::default() },
        Representation { id: "web".into(), name: "Web".into(), mesh_url: Some("/mesh/shared.glb".into()), ..Default::default() },
    ];
    let kind = || Kind { id: "block".into(), name: "Authored".into(), label: "Authored".into(), ..Default::default() };
    let read = |url: &str, limit: usize| {
        assert_eq!(url, source);
        assert!(mesh.len() <= limit);
        Ok(mesh.to_vec())
    };

    let spatial = Block3dSnapshot { object_kind: kind(), representations: rows(), ..Default::default() };
    assert!(writer3d::puzzle3d_catalog_json(&spatial, usize::MAX).is_none());
    assert!(matches!(writer3d::puzzle3d_catalog_transfer(&spatial), Err("unavailable-catalog-byte-file")));
    let writer3d::Puzzle3dCatalogTransfer::Zip(block3d) = writer3d::puzzle3d_catalog_transfer_with(&spatial, read).unwrap() else { panic!("expected attached GLB"); };
    let puzzle = puzzle_reader::decode_catalog_bundle(&block3d).unwrap();
    let projected = &puzzle["objectKinds"][0]["representations"][1];
    assert_eq!(projected["url"].as_str(), Some(bundle::mesh_data_url(mesh).unwrap().as_str()));
    assert_eq!(projected["mime"].as_str(), Some("model/gltf-binary"));
    std::fs::write(output.with_extension("producer3d.zip"), block3d).unwrap();

    let hybrid = Block5dSnapshot { schema: "block.5d".into(), part_kind: kind(), representations: rows(), ..Default::default() };
    assert_eq!(writer5d::puzzle5d_catalog_summary_json(&hybrid).unwrap_err(), "unavailable-catalog-byte-file");
    assert_eq!(writer5d::puzzle5d_geometry_json(&hybrid).unwrap_err(), "unavailable-catalog-byte-file");
    assert_eq!(writer5d::puzzle5d_geometry_bundle(&hybrid).unwrap_err(), "unavailable-catalog-byte-file");
    let block5d = writer5d::puzzle5d_geometry_bundle_with(&hybrid, read).unwrap();
    std::fs::write(output.with_extension("producer5d.zip"), block5d).unwrap();

    if let Ok(storage_url) = std::env::var("SEMIO_TEST_STORAGE_URL") {
        let mut browser = spatial;
        browser.representations[1].mesh_url = Some(storage_url.clone());
        browser.representations[2].mesh_url = Some("/mesh/🧊️hexagonal-cut-concrete-forest-left.glb".into());
        browser.representations.push(Representation {
            id: "stored-second".into(), name: "Second representation".into(), mesh_url: Some(storage_url), ..Default::default()
        });
        let plan = writer3d::puzzle3d_catalog_plan(&browser, [0xbb; 32]).unwrap();
        std::fs::write(output.with_extension("browser-plan.json"), plan.to_string()).unwrap();
    }

}
