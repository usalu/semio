import assert from "node:assert/strict";

const path = "✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🛠️workshop/🧪️tests/🔬️unit/🧩️contributions/🦀️.rs";
const before = globalThis.pocketJigPrefix?.get(path) ?? await Bun.file(path).text();
const anchor = "/// 🧮️ Capabilities from distinct published extensions compose one saved workpiece.";
assert.equal(before.split(anchor).length, 2);
const test = `/// 🪛 Verifies pocket-jig placement and the resulting through-end piloted bore.
#[test]
fn pocket_jig_installed_world_and_direct_admission() {
    use semio_s_artifact_process_process3d_commands::world::{place_capability, world_pointer_down};
    use semio_s_artifact_process_process3d_editor::Process3dCommand;
    use semio_s_artifact_process_process3d_inferences::{ProcessKernelReplay, replay_tree};
    use semio_s_artifact_process_process3d_model::snapshot::{MeasureRecipe, process_working_scene_from_snapshot};
    use semio_s_artifact_process_process3d_modes::windows::workpiece::placement::PLACE_CAPABILITY_UTILITY;

    let fixture: serde_json::Value = serde_json::from_str(include_str!(
        "../../../../../../🧬️schema/💡️inferences/🧪️tests/🧫️cases/pocket-hole-jig.json"
    )).unwrap();
    let nominal = &fixture["cases"][0];
    let [minimum, maximum]: [[f64; 3]; 2] =
        serde_json::from_value(nominal["stock"].clone()).unwrap();
    let [width, depth, height] = std::array::from_fn(|i| maximum[i] - minimum[i]);
    let target: [f64; 3] = serde_json::from_value(nominal["entry"].clone()).unwrap();
    let position = std::array::from_fn(|i| target[i] - (minimum[i] + maximum[i]) * 0.5);

    let (contributions, _) = shipped_extension_inputs();
    let mut app = context::unseeded_app_with_registry();
    let boot = ::semio_framework_async::poll::resolve_ready(app.0.document_text()).unwrap();
    let dsl = boot.dsl.replacen("stock-payload=", "stock-payload=material=timber ", 1);
    assert_ne!(dsl, boot.dsl);
    let text = semio_os_kernel::os_store::text_format::ArtifactTextFiles { dsl, ops: boot.ops };
    ::semio_framework_async::poll::resolve_ready(semio_plugin::artifact_app_laws::load_document_text(
        &mut app.0, &text, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()
    )).unwrap();
    context::install_contributions(&mut app, contributions);
    let initial = app.snapshot().unwrap();
    for step in initial.step_payloads {
        settled_action(&mut app, "removeStep", Some(&DslValue::object([("id".into(), DslValue::String(step.id))])));
    }
    for (field, value) in [("width", width), ("depth", depth), ("height", height), ("posX", 0.0), ("posY", 0.0), ("posZ", 0.0)] {
        let args = DslValue::object([
            ("target".into(), DslValue::String(initial.stock_id.clone())),
            ("field".into(), DslValue::String(field.into())),
            ("value".into(), DslValue::float(value)),
        ]);
        settled_action(&mut app, "patchInspector", Some(&args));
    }
    let add = DslValue::object([
        ("catalogId".into(), DslValue::String("wood".into())),
        ("machineId".into(), DslValue::String("pocketHoleJig".into())),
    ]);
    assert!(published_a_document_mutation(&settled_action(&mut app, "addWorkshopMachine", Some(&add)).1));
    let before = app.snapshot().unwrap();
    let installed = before.workshop.machines.iter().find(|machine| machine.id == "pocketHoleJig").unwrap();
    assert!(matches!(installed.capabilities[0].recipe, MeasureRecipe::PocketJigDrill { .. }));
    let direct = |pointer: Option<[f64; 3]>| {
        let mut fields = vec![
            ("machineId".into(), DslValue::String("pocketHoleJig".into())),
            ("capabilityId".into(), DslValue::String("pocketHole".into())),
        ];
        if let Some(point) = pointer {
            fields.push(("position".into(), DslValue::Array(point.into_iter().map(DslValue::float).collect())));
        }
        DslValue::object(fields)
    };
    assert!(!published_a_document_mutation(&settled_action(&mut app, "addStep", Some(&direct(None))).1));
    let arm = Process3dCommand::PlaceCapability(place_capability::PlaceCapability {
        machine_id: "pocketHoleJig".into(), capability_id: "pocketHole".into(),
    });
    assert!(!published_a_document_mutation(&context::settled_dispatch(&mut app, arm).1));
    let click = |app: &mut context::Process3dApp, position| {
        let pointer = Process3dCommand::WorldPointerDown(world_pointer_down::WorldPointerDown { position });
        published_a_document_mutation(&context::settled_dispatch_with_utility(app, pointer, PLACE_CAPABILITY_UTILITY).1)
    };
    assert!(!click(&mut app, [position[0], position[1], position[2] - height / 4.0]));
    assert_eq!(app.snapshot().unwrap().step_payloads.len(), before.step_payloads.len());
    assert!(click(&mut app, position));
    let after = app.snapshot().unwrap();
    let step = after.step_payloads.last().unwrap();
    let ProcessMeasure::PocketJigDrill { entry, .. } = &step.measure else { panic!("stepped pocket-jig measure") };
    assert!(entry.iter().zip(position).all(|(stored, picked)| (*stored - picked).abs() < 1e-9));
    let mut replay = ProcessKernelReplay::new();
    let scene = process_working_scene_from_snapshot(&after);
    let tree = replay_tree(&mut replay, &scene, None).unwrap();
    tree.require_no_failure().unwrap();
    let pieces: Vec<_> = tree.leaves().collect();
    assert_eq!(pieces.len(), 1);
    let removal = width * depth * height - pieces[0].volume;
    assert!((removal - 2.1845826238942495e-6).abs() < 2.2e-9);
    settled_action(&mut app, "removeStep", Some(&DslValue::object([("id".into(), DslValue::String(step.id.clone()))])));
    assert!(published_a_document_mutation(&settled_action(&mut app, "addStep", Some(&direct(Some(position)))).1));
}

`;
const after = before.replace(anchor, test + anchor);
const check = Bun.spawnSync(["/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt", "--edition", "2024", "--config", "skip_children=true", "--emit", "stdout"], {stdin: Buffer.from(after), stdout: "ignore", stderr: "pipe"});
assert.equal(check.exitCode, 0, check.stderr.toString());
assert(!Bun.argv.includes("--apply"));
export const plannedEdits = [[path, before, after]];
console.log("Staged installed jig fixture against the live workshop harness.");
