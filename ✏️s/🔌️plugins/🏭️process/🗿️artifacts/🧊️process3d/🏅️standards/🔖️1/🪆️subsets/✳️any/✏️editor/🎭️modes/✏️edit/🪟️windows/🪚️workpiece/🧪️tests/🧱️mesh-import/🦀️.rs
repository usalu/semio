extern crate semio_os_kernel as store;
use semio_s_artifact_process_process3d_modes::windows::workpiece;

fn base64_data_url(mime: &str, bytes: &[u8]) -> String {
    let alphabet = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut payload = String::new();
    for chunk in bytes.chunks(3) {
        let word = chunk.iter().enumerate().fold(0u32, |word, (i, byte)| word | (u32::from(*byte) << (16 - 8 * i)));
        for i in 0..4 {
            payload.push(if i <= chunk.len() { alphabet[(word >> (18 - 6 * i) & 63) as usize] as char } else { '=' });
        }
    }
    format!("data:{mime};base64,{payload}")
}

const UNIT_BOX_CORNERS: [[f64; 3]; 8] = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0], [1.0, 0.0, 1.0], [1.0, 1.0, 1.0], [0.0, 1.0, 1.0]];
const UNIT_BOX_TRIANGLES: [[usize; 3]; 12] = [[1, 3, 2], [1, 4, 3], [5, 6, 7], [5, 7, 8], [1, 2, 6], [1, 6, 5], [2, 3, 7], [2, 7, 6], [3, 4, 8], [3, 8, 7], [4, 1, 5], [4, 5, 8]];

fn unit_box_stl() -> Vec<u8> {
    let mut out = vec![0u8; 80];
    out.extend_from_slice(&12u32.to_le_bytes());
    for [a, b, c] in UNIT_BOX_TRIANGLES {
        for float in [0.0f32, 0.0, 0.0].into_iter().chain([a, b, c].into_iter().flat_map(|i| UNIT_BOX_CORNERS[i - 1].map(|v| v as f32))) {
            out.extend_from_slice(&float.to_le_bytes());
        }
        out.extend_from_slice(&[0, 0]);
    }
    out
}

fn unit_box_obj() -> String {
    UNIT_BOX_CORNERS.iter().map(|[x, y, z]| format!("v {x} {y} {z}\n")).chain(UNIT_BOX_TRIANGLES.iter().map(|[a, b, c]| format!("f {a} {b} {c}\n"))).collect()
}

/// 🧪 A box imported from an OBJ file (twelve unmerged coplanar triangles) previews every Cut step like the STEP-imported box does, and a preview that cannot be built names its reason in the engagement status instead of only saying it failed.
#[semio_framework_async_macros::async_test]
async fn obj_imported_stock_previews_cuts_and_failed_previews_name_their_reason() {
    mesh_imported_stock_previews_cuts_and_failed_previews_name_their_reason("box.obj", base64_data_url("text/plain", unit_box_obj().as_bytes())).await;
}

/// 🧪 The same law for a binary STL box.
#[semio_framework_async_macros::async_test]
async fn stl_imported_stock_previews_cuts_and_failed_previews_name_their_reason() {
    mesh_imported_stock_previews_cuts_and_failed_previews_name_their_reason("box.stl", base64_data_url("model/stl", &unit_box_stl())).await;
}

async fn mesh_imported_stock_previews_cuts_and_failed_previews_name_their_reason(name: &str, url: String) {
    use semio_s_artifact_process_process3d_config::Process3dConfig;
    use semio_s_artifact_process_process3d_inferences::processed_volume;
    use semio_s_artifact_process_process3d_kit::editor::process3d::terminology::Process3dLabels;
    use semio_s_artifact_process_process3d_model::snapshot::{process_working_scene_from_snapshot, process_working_scene_to_snapshot, Pose, ProcessMeasure, ProcessStep, Workshop, WorkingSolid};

    let snapshot = semio_s_artifact_process_process3d_io::import_process3d_model(name, &url).expect("mesh box imports").snapshot;
    let mut scene = process_working_scene_from_snapshot(&snapshot);
    assert!(matches!(scene.stock.solid, WorkingSolid::ImportedSolid { .. }));
    let whole = processed_volume(&scene, Some(0)).expect("imported stock previews");
    assert!((whole - 1.0).abs() < 1e-6, "{whole}");
    let step = |id: &str, measure| ProcessStep { input: "stock".into(), id: id.into(), label: id.into(), enabled: true, origin: None, measure };
    let at = |position: [f64; 3]| Pose { position, ..Default::default() };
    scene.steps.push(step("slot", ProcessMeasure::Cut { tool: WorkingSolid::Box { width: 0.2, depth: 2.0, height: 2.0 }, pose: at([0.5, 0.5, 0.5]) }));
    scene.steps.push(step("notch", ProcessMeasure::Cut { tool: WorkingSolid::Box { width: 0.3, depth: 0.3, height: 0.3 }, pose: at([1.0, 1.0, 1.0]) }));
    scene.steps.push(step("bore", ProcessMeasure::Drill { radius: 0.05, depth: 0.5, pose: at([0.2, 0.5, 1.0]) }));
    let slotted = processed_volume(&scene, Some(1)).expect("slot previews");
    assert!((slotted - 0.8).abs() < 1e-6, "{slotted}");
    let notched = processed_volume(&scene, Some(2)).expect("notch previews");
    assert!((notched - (0.8 - 0.15_f64.powi(3))).abs() < 1e-6, "{notched}");
    processed_volume(&scene, Some(3)).expect("bore previews");

    let mut broken = scene.clone();
    broken.steps.push(step("mesh", ProcessMeasure::Attach { component: WorkingSolid::ImportedMesh { mesh_url: "data:model/gltf-binary;base64,AAAA".into() }, pose: at([0.0, 0.0, 0.0]) }));
    let snapshot = process_working_scene_to_snapshot(&broken, Workshop::default());
    let config = Process3dConfig { resolved_up_to: Some(broken.steps.len()), ..Default::default() };
    let english = workpiece::engagement(&snapshot, &config, "select", &Process3dLabels::NATIVE_EN).status.unwrap();
    assert!(english[0].text.contains("Preview failed: "), "{english:?}");
    let german = workpiece::engagement(&snapshot, &config, "select", &Process3dLabels::NATIVE_DE).status.unwrap();
    assert!(german[0].text.contains("Vorschau fehlgeschlagen: "), "{german:?}");
}


/// 🪚 Centered mesh imports retain real stock volume after a generic saw cut at the stock edge.
#[semio_framework_async_macros::async_test]
async fn small_centered_mesh_stock_saw_preview() {
    use semio_s_artifact_process_process3d_inferences::processed_volume;
    use semio_s_artifact_process_process3d_model::snapshot::{process_working_scene_from_snapshot, process_working_scene_to_snapshot, Pose, ProcessMeasure, ProcessStep, Workshop, WorkingSolid};
    use semio_s_artifact_process_process3d_config::Process3dConfig;
    use semio_s_artifact_process_process3d_kit::editor::process3d::terminology::Process3dLabels;

    for dimensions in [[0.045, 0.045, 0.045], [0.3, 0.2, 0.1]] {
        let corners = UNIT_BOX_CORNERS.map(|point| std::array::from_fn::<_, 3, _>(|i| (point[i] - 0.5) * dimensions[i]));
        let obj: String = corners.iter().map(|[x, y, z]| format!("v {x} {y} {z}\n")).chain(UNIT_BOX_TRIANGLES.iter().map(|[a, b, c]| format!("f {a} {b} {c}\n"))).collect();
        let mut stl = vec![0u8; 80];
        stl.extend_from_slice(&12u32.to_le_bytes());
        for [a, b, c] in UNIT_BOX_TRIANGLES {
            for float in [0.0f32; 3].into_iter().chain([a, b, c].into_iter().flat_map(|i| corners[i - 1].map(|v| v as f32))) {
                stl.extend_from_slice(&float.to_le_bytes());
            }
            stl.extend_from_slice(&[0, 0]);
        }
        for (name, url) in [("box.obj", base64_data_url("text/plain", obj.as_bytes())), ("box.stl", base64_data_url("model/stl", &stl))] {
            let snapshot = semio_s_artifact_process_process3d_io::import_process3d_model(name, &url).expect("mesh box imports").snapshot;
            let mut scene = process_working_scene_from_snapshot(&snapshot);
            let quantized = dimensions.map(|dimension| f64::from((dimension / 2.0) as f32) * 2.0);
            let whole = quantized.iter().product::<f64>();
            let imported = processed_volume(&scene, Some(0)).expect("stock previews");
            assert!((imported - whole).abs() <= whole * 1e-6, "{name} {dimensions:?}: imported {imported} != {whole}");
            scene.steps.push(ProcessStep { input: "stock".into(), id: "saw".into(), label: "saw".into(), enabled: true, origin: None, measure: ProcessMeasure::Cut { tool: WorkingSolid::Box { width: 0.05, depth: 0.5, height: 0.5 }, pose: Pose { position: [dimensions[0] / 2.0, 0.0, 0.0], ..Default::default() } } });
            let remaining = processed_volume(&scene, Some(1)).expect("saw cut previews");
            let expected = (quantized[0] / 2.0 + dimensions[0] / 2.0 - 0.025) * quantized[1] * quantized[2];
            assert!(remaining.is_finite() && remaining > 0.0 && remaining < imported, "{name} {dimensions:?}: cut did not decrease {imported} to {remaining}");
            assert!((remaining - expected).abs() <= expected * 1e-6, "{name} {dimensions:?}: {remaining} != {expected}");
            let snapshot = process_working_scene_to_snapshot(&scene, Workshop::default());
            let config = Process3dConfig { resolved_up_to: Some(1), ..Default::default() };
            let status = workpiece::engagement(&snapshot, &config, "select", &Process3dLabels::NATIVE_EN).status.unwrap();
            assert!(!status[0].text.contains("Preview failed"), "{name}: {status:?}");
        }
    }
}

/// 🪚 Every export format of a processed stock re-imports as the processed solid, never as the original stock; the saw's own box is cut through the stock, from its corner and as an enclosed void.
#[semio_framework_async_macros::async_test]
async fn exported_cut_stock_reimports_cut_in_every_format() {
    use semio_s_artifact_process_process3d_inferences::processed_volume;
    use semio_s_artifact_process_process3d_model::snapshot::{process_working_scene_from_snapshot, Pose, ProcessMeasure, ProcessStep, ProcessWorkingScene, Stock, WorkingSolid};

    for (case, tool, position) in [("through slot", [0.05, 0.5, 1.0], [0.5, 0.0, 0.0]), ("corner notch", [0.05, 0.5, 0.5], [0.0, 0.0, 0.0]), ("enclosed void", [0.05, 0.5, 0.5], [0.4, 0.25, 0.25])] {
        let [width, depth, height] = tool;
        let step = ProcessStep { input: "stock".into(), id: "saw".into(), label: "saw".into(), enabled: true, origin: None, measure: ProcessMeasure::Cut { tool: WorkingSolid::Box { width, depth, height }, pose: Pose { position, ..Default::default() } } };
        let scene = ProcessWorkingScene { stock: Stock { solid: WorkingSolid::Box { width: 1.0, depth: 1.0, height: 1.0 }, ..Default::default() }, steps: vec![step] };
        let cut = processed_volume(&scene, Some(1)).expect("cut previews");
        assert!(cut < 0.99, "{case}: {cut}");
        for (format, name, mime) in [("obj", "cut.obj", "text/plain"), ("stl", "cut.stl", "model/stl"), ("step", "cut.step", "text/plain")] {
            let export = semio_s_artifact_process_process3d_io::export_process3d_model(&semio_s_artifact_process_process3d_model::snapshot::process_working_scene_to_snapshot(&scene, Default::default()), Some(1), format).expect("exports").expect("has a solid");
            let semio_framework::DslValue::String(payload) = export.data else { panic!("{format}: string payload") };
            let bytes = if export.encoding.is_some() { base64_codec::base64_standard_decode(&payload).expect("base64") } else { payload.into_bytes() };
            let snapshot = semio_s_artifact_process_process3d_io::import_process3d_model(name, &base64_data_url(mime, &bytes)).unwrap_or_else(|error| panic!("{case} {format}: {error:?}")).snapshot;
            let reloaded = processed_volume(&process_working_scene_from_snapshot(&snapshot), Some(0)).expect("reloaded stock previews");
            assert!((reloaded - cut).abs() < 1e-6, "{case} {format}: reloaded volume {reloaded} != cut volume {cut}");
        }
    }
}
