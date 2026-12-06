use super::*;
use semio_framework_3d_brep_engine::BrepKernel;
use semio_framework_3d_brep_construction::primitives::make_box;

#[semio_framework_async_macros::async_test]
async fn box_round_trip_topology_counts() {
    let mut body = Body::new();
    let mut rec = OpRecorder::new();
    let solid = make_box(&mut body, 2.0, 3.0, 4.0, &mut rec).unwrap();
    let step = write_step(&body, &[solid]).unwrap();
    assert!(step.contains("MANIFOLD_SOLID_BREP"));
    assert!(step.contains("ADVANCED_FACE"));
    let read = read_step(&step).unwrap();
    assert_eq!(read.vertices.len(), 8);
    assert_eq!(read.edges.len(), 12);
    assert_eq!(read.faces.len(), 6);
    assert_eq!(read.solids.len(), 1);
}

#[semio_framework_async_macros::async_test]
async fn write_step_rejects_empty_solids() {
    let body = Body::new();
    assert!(write_step(&body, &[]).is_err());
}

#[semio_framework_async_macros::async_test]
async fn read_step_rejects_missing_data_section() {
    assert!(read_step("ISO-10303-21;").is_err());
}

#[semio_framework_async_macros::async_test]
async fn import_step_merges_and_keeps_prior_handles_resolvable() {
    let mut k = semio_framework_3d_brep_engine::Brep::new();
    let original = k.box_prim_sync(1.0, 1.0, 1.0).expect("box");
    let step_text = export_step(&k,std::slice::from_ref(&original)).expect("export");
    let imported = import_step(&mut k,&step_text).expect("import");
    assert!(k.kind(&original).is_ok(), "a handle minted before import must still resolve");
    assert!((k.volume(&original).unwrap() - 1.0).abs() < 1e-6, "the original solid's own geometry must be untouched");
    assert_eq!(imported.len(), 1);
    assert!((k.volume(&imported[0]).unwrap() - 1.0).abs() < 1e-2, "the round-tripped solid should have the same volume");
}

#[semio_framework_async_macros::async_test]
async fn cut_solid_round_trips_with_its_cut() {
    for (case, tool, at) in [("through slot", [0.05, 0.5, 1.0], [0.5, 0.0, 0.0]), ("corner notch", [0.05, 0.5, 0.5], [0.0, 0.0, 0.0]), ("enclosed void", [0.05, 0.5, 0.5], [0.4, 0.25, 0.25])] {
        let mut k = semio_framework_3d_brep_engine::Brep::new();
        let (b, t) = (k.box_prim_sync(1.0, 1.0, 1.0).unwrap(), k.box_prim_sync(tool[0], tool[1], tool[2]).unwrap());
        let t = k.translate(&t, at).unwrap();
        let cut = k.cut(&b, &t).unwrap();
        let text = export_step_with_length_prefix(&k, &[cut.clone()], "$").unwrap();
        let back = import_step(&mut k, &text).unwrap();
        assert!((k.volume(&back[0]).unwrap() - k.volume(&cut).unwrap()).abs() < 1e-6, "{case}: {} != {}\n{text}", k.volume(&back[0]).unwrap(), k.volume(&cut).unwrap());
    }
}
