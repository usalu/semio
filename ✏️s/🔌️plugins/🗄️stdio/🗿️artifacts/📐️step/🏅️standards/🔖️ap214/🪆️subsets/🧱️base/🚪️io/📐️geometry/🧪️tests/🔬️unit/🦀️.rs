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
        let back = import_step_in(&mut k, &text, StepLengthUnit::Metres).unwrap();
        assert!((k.volume(&back[0]).unwrap() - k.volume(&cut).unwrap()).abs() < 1e-6, "{case}: {} != {}\n{text}", k.volume(&back[0]).unwrap(), k.volume(&cut).unwrap());
    }
}

#[semio_framework_async_macros::async_test]
async fn declared_length_unit_scales_the_imported_solid() {
    let mut source = semio_framework_3d_brep_engine::Brep::new();
    let solid = source.box_prim_sync(2.0, 3.0, 4.0).unwrap();
    let text = export_step(&source, std::slice::from_ref(&solid)).unwrap();
    for row in include_str!("import-units.tsv").lines() {
        let (prefix, millimetres) = row.split_once('\t').unwrap();
        let millimetres: f64 = millimetres.parse().unwrap();
        let declared = text.replace("SI_UNIT(.MILLI.,.METRE.)", &format!("SI_UNIT({prefix},.METRE.)"));
        for (unit, factor) in [(StepLengthUnit::Millimetres, millimetres), (StepLengthUnit::Metres, millimetres / 1000.0)] {
            let mut target = semio_framework_3d_brep_engine::Brep::new();
            let imported = import_step_in(&mut target, &declared, unit).unwrap();
            let expected = 24.0 * factor.powi(3);
            let volume = target.volume(&imported[0]).unwrap();
            assert!((volume - expected).abs() < 1e-6 * expected, "{prefix} {unit:?}: {volume} != {expected}");
        }
    }
}

#[semio_framework_async_macros::async_test]
async fn conversion_and_prefixed_units_scale_and_are_reported() {
    let mut source = semio_framework_3d_brep_engine::Brep::new();
    let solid = source.box_prim_sync(2.0, 3.0, 4.0).unwrap();
    let text = export_step(&source, std::slice::from_ref(&solid)).unwrap();
    for row in include_str!("import-adjustments.tsv").lines() {
        let [name, declaration, millimetres, code] = row.split('\t').collect::<Vec<_>>()[..] else { panic!("malformed fixture row") };
        let millimetres: f64 = millimetres.parse().unwrap();
        let declared = text.replace("( LENGTH_UNIT() NAMED_UNIT(*) SI_UNIT(.MILLI.,.METRE.) );", declaration);
        assert_ne!(declared, text, "{name}");
        let mut target = semio_framework_3d_brep_engine::Brep::new();
        let imported = import_step_reported(&mut target, &declared, StepLengthUnit::Millimetres).unwrap();
        let expected = 24.0 * millimetres.powi(3);
        let volume = target.volume(&imported.shapes[0]).unwrap();
        assert!((volume - expected).abs() < 1e-6 * expected, "{name}: {volume} != {expected}");
        assert_eq!(imported.adjustments.iter().map(StepAdjustment::code).collect::<Vec<_>>(), [code], "{name}");
        let unreported = import_step(&mut target, &declared);
        assert_eq!(unreported.is_err(), code == "step.import.length-unit-assumed", "{name}");
    }
}

#[semio_framework_async_macros::async_test]
async fn each_solid_follows_the_unit_of_its_representation_context() {
    let mut source = semio_framework_3d_brep_engine::Brep::new();
    let first = source.box_prim_sync(2.0, 3.0, 4.0).unwrap();
    let second = source.box_prim_sync(2.0, 2.0, 2.0).unwrap();
    let text = export_step(&source, &[first, second]).unwrap();
    let line = text.lines().find(|line| line.contains("ADVANCED_BREP_SHAPE_REPRESENTATION")).unwrap();
    let references = parse_refs(line);
    let [representation, a, b, context] = references[..] else { panic!("unexpected writer layout: {line}") };
    let inch = include_str!("import-adjustments.tsv").lines().next().unwrap().split('\t').nth(1).unwrap();
    let split = format!("#{representation} = ADVANCED_BREP_SHAPE_REPRESENTATION('mm', (#{a}), #{context});\n#900010 = ADVANCED_BREP_SHAPE_REPRESENTATION('inch', (#{b}), #900011);\n#900011 = ( GEOMETRIC_REPRESENTATION_CONTEXT(3) GLOBAL_UNIT_ASSIGNED_CONTEXT((#900012)) REPRESENTATION_CONTEXT('','') );\n#900012 = {inch}");
    let mut target = semio_framework_3d_brep_engine::Brep::new();
    let imported = import_step_reported(&mut target, &text.replace(line, &split), StepLengthUnit::Millimetres).unwrap();
    for (shape, expected) in imported.shapes.iter().zip([24.0, 8.0 * 25.4_f64.powi(3)]) {
        let volume = target.volume(shape).unwrap();
        assert!((volume - expected).abs() < 1e-6 * expected, "{volume} != {expected}");
    }
    assert_eq!(imported.adjustments, [StepAdjustment::LengthUnitConverted { unit: "INCH".into(), millimetres: 25.4 }]);
}

#[semio_framework_async_macros::async_test]
async fn several_solids_import_as_one_reported_compound() {
    for row in include_str!("import-solids.tsv").lines() {
        let [sizes, volume] = row.split('\t').collect::<Vec<_>>()[..] else { panic!("malformed fixture row") };
        let mut source = semio_framework_3d_brep_engine::Brep::new();
        let solids: Vec<_> = sizes.split(';').map(|size| {
            let [w, d, h] = size.split(' ').map(|value| value.parse::<f64>().unwrap()).collect::<Vec<_>>()[..] else { panic!("malformed fixture size") };
            source.box_prim_sync(w, d, h).unwrap()
        }).collect();
        let text = export_step(&source, &solids).unwrap();
        let mut target = semio_framework_3d_brep_engine::Brep::new();
        let (shape, adjustments) = import_step_solid(&mut target, &text).unwrap();
        let expected: f64 = volume.parse().unwrap();
        assert!((target.volume(&shape).unwrap() - expected).abs() < 1e-6 * expected, "{sizes}");
        let combined = (solids.len() > 1).then_some(StepAdjustment::SolidsCombined { count: solids.len() });
        assert_eq!(adjustments, combined.into_iter().collect::<Vec<_>>(), "{sizes}");
        let placed = text.replacen("DATA;", "DATA;\n#900030 = MAPPED_ITEM('',#900031,#900032);", 1);
        let (_, adjustments) = import_step_solid(&mut target, &placed).unwrap();
        assert_eq!(adjustments.first(), Some(&StepAdjustment::PlacementsNotApplied { count: 1 }), "{sizes}");
    }
}

#[semio_framework_async_macros::async_test]
async fn compounds_export_one_product_per_solid_and_shared_solids_once() {
    for row in include_str!("import-solids.tsv").lines() {
        let [sizes, volume] = row.split('\t').collect::<Vec<_>>()[..] else { panic!("malformed fixture row") };
        let mut source = semio_framework_3d_brep_engine::Brep::new();
        let solids: Vec<_> = sizes.split(';').map(|size| {
            let [w, d, h] = size.split(' ').map(|value| value.parse::<f64>().unwrap()).collect::<Vec<_>>()[..] else { panic!("malformed fixture size") };
            source.box_prim_sync(w, d, h).unwrap()
        }).collect();
        let compound = source.compound_sync(&solids).unwrap();
        let text = export_step(&source, &[compound, solids[0].clone()]).unwrap();
        for entity in ["= PRODUCT(", "= MANIFOLD_SOLID_BREP(", "= SHAPE_DEFINITION_REPRESENTATION("] {
            assert_eq!(text.matches(entity).count(), solids.len(), "{sizes}: {entity}");
        }
        let mut target = semio_framework_3d_brep_engine::Brep::new();
        let (shape, _) = import_step_solid(&mut target, &text).unwrap();
        let expected: f64 = volume.parse().unwrap();
        assert!((target.volume(&shape).unwrap() - expected).abs() < 1e-6 * expected, "{sizes}");
    }
}
