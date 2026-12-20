extern crate semio_os_kernel as store;
use semio_s_artifact_process_process3d_model::standards::v1::subsets::any::io::text::snapshot::*;
use semio_s_artifact_process_process3d_model::snapshot::Process3dSnapshot;

use semio_s_artifact_process_process3d_model::{snapshot::empty_process3d_snapshot, snapshot::process_working_scene_to_snapshot, snapshot::Capability, snapshot::CapabilityDuration, snapshot::CapabilityParameter, snapshot::CapabilityRule, snapshot::CatalogText, snapshot::Comparison, snapshot::DiscOrientation, snapshot::MachineCatalog, snapshot::MeasureKind, snapshot::MeasureRecipe, snapshot::ParameterUnit, snapshot::Pose, snapshot::ProcessMeasure, snapshot::ProcessStep, snapshot::ProcessWorkingScene, snapshot::RuleOperand, snapshot::RuleSeverity, snapshot::StepOrigin, snapshot::Stock, snapshot::StockQuantity, snapshot::WorkingSolid, snapshot::Workshop, snapshot::WorkshopMachine, GenericCatalog};

fn cut_step(id: &str) -> ProcessStep {
    ProcessStep { input: String::new(), id: id.into(), label: "Cut".into(), enabled: true, origin: None, measure: ProcessMeasure::Cut { tool: WorkingSolid::Box { width: 0.1, depth: 0.1, height: 0.1 }, pose: Pose::default() } }
}

fn drill_step(id: &str) -> ProcessStep {
    ProcessStep { input: String::new(),
        id: id.into(),
        label: "Drill".into(),
        enabled: true,
        origin: Some(StepOrigin { machine_id: "circularSaw".into(), capability_id: "crosscut".into() }),
        measure: ProcessMeasure::Drill { radius: 0.02, depth: 0.3, pose: Pose::default() },
    }
}

fn attach_step(id: &str) -> ProcessStep {
    ProcessStep { input: String::new(),
        id: id.into(),
        label: "Attach".into(),
        enabled: false,
        origin: None,
        measure: ProcessMeasure::Attach { component: WorkingSolid::Sphere { radius: 0.05 }, pose: Pose { position: [0.1, -0.2, 0.3], axis: [0.0, 1.0, 0.0], angle: 1.2 } },
    }
}

fn chained(mut scene: ProcessWorkingScene) -> ProcessWorkingScene {
    let mut input = scene.stock.id.clone();
    for step in &mut scene.steps {
        step.input = std::mem::replace(&mut input, semio_s_artifact_process_process3d_model::snapshot::piece_id(&step.id, 0));
    }
    scene
}

fn imported_mesh_stock() -> Stock {
    Stock { material: None, id: "stock".into(), label: "Imported GLB".into(), solid: WorkingSolid::ImportedMesh { mesh_url: "data:model/gltf-binary;base64,AAAA".into() }, pose: Pose::default() }
}

fn circular_saw_machine() -> WorkshopMachine {
    let text = CatalogText::new;
    let length = |id: &str, en: &str, de: &str, value: f64| CapabilityParameter { id: id.into(), label: text(en, de), value, unit: ParameterUnit::Length, min: 0.001, max: 1.0, step: 0.001 };
    WorkshopMachine {
        id: "circularSaw".into(),
        label: text("Circular Saw", "Handkreissäge"),
        description: text("A handheld saw.", "Eine Handkreissäge."),
        icon_id: "scissors".into(),
        catalog_id: Some("wood".into()),
        capabilities: vec![Capability {
            id: "crosscut".into(),
            label: text("Crosscut", "Querschnitt"),
            description: text("Cuts across the grain.", "Schneidet quer zur Faser."),
            icon_id: "scissors".into(),
            recipe: MeasureRecipe::DiscCut { diameter: "bladeDiameter".into(), kerf: "kerf".into(), orientation: DiscOrientation::EdgeOn {} },
            parameters: vec![length("bladeDiameter", "Blade Diameter", "Sägeblattdurchmesser", 0.184), length("kerf", "Kerf", "Schnittfuge", 0.002)],
            rules: vec![CapabilityRule {
                id: "width-fits-blade".into(),
                left: RuleOperand::Stock { quantity: StockQuantity::Width },
                comparison: Comparison::AtLeast,
                right: RuleOperand::Parameter { id: "bladeDiameter".into() },
                factor: 1.0,
                margin: 0.0,
                severity: RuleSeverity::Error,
                message: text("The stock must be wider than the blade.", "Das Werkstück muss breiter als das Sägeblatt sein."),
            }],
            duration: CapabilityDuration { setup_seconds: 5.0, seconds_per_cubic_meter: 90.0 },
        }],
    }
}

/// 📜️ A document exercising every `WorkingSolid`/`ProcessMeasure` shape, both `origin` states,
/// and a non-default workshop machine (3-deep nesting), so the DSL round trip covers the full
/// grammar. Real composed children minted from a literal `ProcessWorkingScene`
/// (`process_working_scene_to_snapshot`), never a bare/hand-built handle.
fn sample_document() -> Process3dSnapshot {
    let scene = chained(ProcessWorkingScene {
        stock: Stock { material: None, id: "beam".into(), label: "Timber Beam".into(), solid: WorkingSolid::Box { width: 2.4, depth: 0.12, height: 0.24 }, pose: Pose { position: [0.0, 0.0, 0.12], axis: [0.0, 0.0, 1.0], angle: 0.0 } },
        steps: vec![cut_step("cut-1"), drill_step("drill-1"), attach_step("attach-1")],
    });
    process_working_scene_to_snapshot(&scene, Workshop { machines: vec![circular_saw_machine()] })
}

#[semio_framework_async_macros::async_test]
async fn process3d_dsl_round_trips() {
    semio_os_store_test_support::assert_dsl_round_trip(&sample_document());
    semio_os_store_test_support::assert_dsl_round_trip(&empty_process3d_snapshot());
}

#[semio_framework_async_macros::async_test]
async fn process3d_dsl_round_trips_imported_solid_shapes() {
    let scene = ProcessWorkingScene {
        stock: imported_mesh_stock(),
        steps: vec![
            cut_step("cut-1"),
            drill_step("drill-1"),
            attach_step("attach-1"),
            ProcessStep { input: String::new(), id: "imported-tool".into(), label: "Imported Cut".into(), enabled: true, origin: None, measure: ProcessMeasure::Cut { tool: semio_s_artifact_process_process3d_model::snapshot::pack_imported_brep(&semio_s_artifact_process_process3d_model::snapshot::brep_snapshot_for_working_solid(&WorkingSolid::Sphere { radius: 0.5 })).expect("exact sphere fixture"), pose: Pose::default() } },
        ],
    };
    let document = process_working_scene_to_snapshot(&scene, Workshop { machines: vec![circular_saw_machine()] });
    semio_os_store_test_support::assert_dsl_round_trip(&document);
}

#[semio_framework_async_macros::async_test]
async fn timber_example_fixture_parses_and_round_trips() {
    let document = parse_dsl(PROCESS_3D_TIMBER_EXAMPLE_TEXT).expect("parse timber example");
    assert_eq!(document, process_working_scene_to_snapshot(&timber_beam_joinery_scene(), geometry_workshop()));
    semio_os_store_test_support::assert_dsl_round_trip(&document);
}

#[semio_framework_async_macros::async_test]
async fn drilled_plate_example_fixture_parses_and_round_trips() {
    let document = parse_dsl(PROCESS_3D_PLATE_EXAMPLE_TEXT).expect("parse drilled plate example");
    assert_eq!(document, process_working_scene_to_snapshot(&drilled_plate_scene(), geometry_workshop()));
    semio_os_store_test_support::assert_dsl_round_trip(&document);
}

//#region 🔖️FixtureRegeneration
/// 🏭️ The embedded geometry capabilities shared by the authored example scenes.
fn geometry_workshop() -> Workshop {
    Workshop { machines: GenericCatalog.machines() }
}

/// 🪵️ A believable four-step joinery sequence on a real timber beam: crosscut to length, cut a
/// lap joint, drill a dowel hole, then plug it — each against a machine/capability that actually
/// exists in `geometry_workshop()`. Every tool pose is inside the stock on purpose: `box_prim` is
/// ORIGIN-CENTRED (`🧰️framework/🔨️modules/🧊️3d/🥽️mesh/🦀️.rs:415-421`), so this 3.0×0.2×0.3 beam
/// posed at `z = 0.15` occupies `x ∈ [-1.5, 1.5]`, `y ∈ [-0.1, 0.1]`, `z ∈ [0.0, 0.3]` — a tool
/// outside that box is a silent no-op and the step would leave the rendered mesh unchanged.
fn timber_beam_joinery_scene() -> ProcessWorkingScene {
    let beam_top_z = 0.30;
    chained(ProcessWorkingScene {
        stock: Stock { material: None, id: "beam".into(), label: "Timber Beam".into(), solid: WorkingSolid::Box { width: 3.0, depth: 0.2, height: 0.3 }, pose: Pose { position: [0.0, 0.0, 0.15], ..Pose::default() } },
        steps: vec![
            ProcessStep { input: String::new(),
                id: "crosscut".into(),
                label: "Crosscut To Length".into(),
                enabled: true,
                origin: Some(StepOrigin { machine_id: "saw".into(), capability_id: "cut".into() }),
                measure: ProcessMeasure::Cut { tool: WorkingSolid::Box { width: 0.02, depth: 0.3, height: 0.4 }, pose: Pose { position: [1.35, 0.0, 0.15], ..Pose::default() } },
            },
            ProcessStep { input: String::new(),
                id: "lap-joint-cut".into(),
                label: "Cut Lap Joint".into(),
                enabled: true,
                origin: Some(StepOrigin { machine_id: "saw".into(), capability_id: "cut".into() }),
                measure: ProcessMeasure::Cut { tool: WorkingSolid::Box { width: 0.3, depth: 0.2, height: 0.08 }, pose: Pose { position: [0.6, 0.0, beam_top_z - 0.04], ..Pose::default() } },
            },
            ProcessStep { input: String::new(),
                id: "dowel-drill".into(),
                label: "Drill Dowel Hole".into(),
                enabled: true,
                origin: Some(StepOrigin { machine_id: "drill".into(), capability_id: "drill".into() }),
                measure: ProcessMeasure::Drill { radius: 0.004, depth: 0.08, pose: Pose { position: [0.6, 0.05, beam_top_z - 0.10], ..Pose::default() } },
            },
            ProcessStep { input: String::new(),
                id: "dowel-attach".into(),
                label: "Insert Dowel".into(),
                enabled: true,
                origin: Some(StepOrigin { machine_id: "attacher".into(), capability_id: "attach".into() }),
                measure: ProcessMeasure::Attach { component: WorkingSolid::Cylinder { radius: 0.004, height: 0.12 }, pose: Pose { position: [0.6, 0.05, beam_top_z - 0.08], ..Pose::default() } },
            },
        ],
    })
}

/// 🧱️ A four-hole bolt pattern drilled clear through a real plate, against the default generic
/// workshop's `drill`/`drill` capability. The plate is origin-centred too, so the pattern sits inside
/// `x ∈ [-0.6, 0.6]`, `y ∈ [-0.4, 0.4]`, and each bore is deeper than the 0.02 plate so it cuts
/// through instead of meeting its faces coincidentally.
fn drilled_plate_scene() -> ProcessWorkingScene {
    let z = 0.01;
    let hole = |id: &str, label: &str, x: f64, y: f64| ProcessStep { input: String::new(),
        id: id.into(),
        label: label.into(),
        enabled: true,
        origin: Some(StepOrigin { machine_id: "drill".into(), capability_id: "drill".into() }),
        measure: ProcessMeasure::Drill { radius: 0.008, depth: 0.06, pose: Pose { position: [x, y, z], ..Pose::default() } },
    };
    chained(ProcessWorkingScene {
        stock: Stock { material: None, id: "plate".into(), label: "Plate".into(), solid: WorkingSolid::Box { width: 1.2, depth: 0.8, height: 0.02 }, pose: Pose { position: [0.0, 0.0, z], ..Pose::default() } },
        steps: vec![hole("drill-1", "Drill Corner 1", -0.45, -0.28), hole("drill-2", "Drill Corner 2", 0.45, -0.28), hole("drill-3", "Drill Corner 3", -0.45, 0.28), hole("drill-4", "Drill Corner 4", 0.45, 0.28)],
    })
}

/// 🌲️ Seven operations on the real hexagonal-cut concrete forest piece
/// (`REFERENCE_SOLID_CONCRETE_FOREST_LEFT`, posed so its 10.8 m × 4.68 m footprint is centred on
/// the origin and it stands on `z = 0`): the wall saw scores the slab full-depth across its
/// width (`x = 5.4`, 0.32 m from the top — the beam underneath keeps both halves joined), the
/// diamond saw relieves that beam from below on the same line, the wire saw severs the right
/// column at `z = 1.2`, the core drill takes a 0.2 m core sample out of the slab, the rotary
/// hammer drills a Ø20 anchor hole, the anchor setter sets an M16 anchor into it (seated 10 mm
/// into the hole floor — a chemical anchor before grouting — and standing 30 mm proud), and the
/// surface grinder takes 5 mm off a pad-sized patch of the slab top. Every tool sits inside the
/// piece's own coordinates (slab `z ∈ [2.735, 3.0]`, beams `[2.285, 2.735]`, columns at
/// `(2.7, 2.338)`/`(8.1, 2.338)`), shifted by the stock pose into world space. Each geometry was
/// probed against the kernel first (ticket `26/09/16/PROCESS-CONCRETE-FOREST-EXAMPLE`): a through
/// core and a coincident-wall anchor still fail the boolean on this piece, which is why the core
/// is blind and the hole is 2 mm wider than the anchor.
fn concrete_forest_scene() -> ProcessWorkingScene {
    let offset = [-5.0, -2.0, 0.0];
    let at = |x: f64, y: f64, z: f64| Pose { position: [x + offset[0], y + offset[1], z + offset[2]], ..Pose::default() };
    let step = |id: &str, label: &str, machine_id: &str, capability_id: &str, measure: ProcessMeasure| ProcessStep { input: String::new(), id: id.into(), label: label.into(), enabled: true, origin: Some(StepOrigin { machine_id: machine_id.into(), capability_id: capability_id.into() }), measure };
    chained(ProcessWorkingScene {
        stock: Stock { material: None, id: semio_s_artifact_process_process3d_model::snapshot::REFERENCE_SOLID_CONCRETE_FOREST_LEFT.into(), label: "Hexagonal Cut Concrete Forest Left".into(), solid: WorkingSolid::Reference { reference_id: semio_s_artifact_process_process3d_model::snapshot::REFERENCE_SOLID_CONCRETE_FOREST_LEFT.into() }, pose: Pose { position: offset, ..Pose::default() } },
        steps: vec![
            step("wall-saw-cut", "Wall Saw Slab Cut", "saw", "cut", ProcessMeasure::Cut { tool: WorkingSolid::Box { width: 0.0045, depth: 6.0, height: 0.32 }, pose: at(5.4, 2.3385, 2.84) }),
            step("beam-relief-cut", "Diamond Saw Beam Relief", "saw", "cut", ProcessMeasure::Cut { tool: WorkingSolid::Box { width: 0.004, depth: 0.5, height: 0.125 }, pose: at(5.4, 2.338, 2.3475) }),
            step("column-wire-cut", "Wire Saw Column Cut", "saw", "cut", ProcessMeasure::Cut { tool: WorkingSolid::Box { width: 1.0, depth: 1.0, height: 0.011 }, pose: at(8.1, 2.338, 1.2) }),
            step("core-sample", "Core Sample", "drill", "drill", ProcessMeasure::Drill { radius: 0.051, depth: 0.4, pose: at(6.0, 3.6, 3.0) }),
            step("anchor-hole", "Anchor Hole", "drill", "drill", ProcessMeasure::Drill { radius: 0.010, depth: 0.16, pose: at(4.5, 1.2, 2.93) }),
            step("anchor-set", "Set Anchor", "attacher", "attach", ProcessMeasure::Attach { component: WorkingSolid::Cylinder { radius: 0.008, height: 0.19 }, pose: at(4.5, 1.2, 2.935) }),
            step("surface-grind", "Grind Surface Patch", "saw", "cut", ProcessMeasure::Cut { tool: WorkingSolid::Cylinder { radius: 0.125, height: 0.01 }, pose: at(3.5, 3.5, 3.0) }),
        ],
    })
}

/// 🌲️ The shipped concrete forest fixture is exactly `concrete_forest_scene()` on
/// `geometry_workshop()` — regenerate it (below) whenever either changes.
#[semio_framework_async_macros::async_test]
async fn concrete_forest_example_fixture_is_the_authored_scene() {
    let document = parse_dsl(PROCESS_3D_CONCRETE_FOREST_EXAMPLE_TEXT).expect("parse concrete forest example");
    let authored = process_working_scene_to_snapshot(&concrete_forest_scene(), geometry_workshop());
    assert_eq!(document, authored);
    semio_os_store_test_support::assert_dsl_round_trip(&document);
}

/// 🧱️ Every step's origin resolves to a real capability of the example's own workshop, whose recipe
/// builds the measure kind the step carries.
#[semio_framework_async_macros::async_test]
async fn concrete_forest_example_origins_resolve_to_matching_capabilities() {
    let document = parse_dsl(PROCESS_3D_CONCRETE_FOREST_EXAMPLE_TEXT).expect("parse concrete forest example");
    for step in &document.step_payloads {
        let origin = step.origin.as_ref().expect("every step has an origin");
        let (_, capability) = semio_s_artifact_process_process3d_inferences::find_capability(&document.workshop, &origin.machine_id, &origin.capability_id).expect("origin names a workshop capability");
        let expected = match capability.recipe.measure_kind() {
            semio_s_artifact_process_process3d_model::snapshot::MeasureKind::Cut => "cut",
            semio_s_artifact_process_process3d_model::snapshot::MeasureKind::Drill => "drill",
            semio_s_artifact_process_process3d_model::snapshot::MeasureKind::Attach => "attach",
            other => panic!("generic capability {} builds the unexpected kind {other:?}", capability.id),
        };
        assert_eq!(step.measure.kind_slug(), expected, "step {} measure matches its capability's recipe kind", step.id);
    }
}

/// 🧊️ The kernel replays the whole concrete forest timeline on the real STEP piece: the stock
/// alone measures the piece's true volume (14.0998 m³, the GLB export's own signed volume), and
/// every cut step removes material while the anchor adds it — so no step is a silent no-op.
#[semio_framework_async_macros::async_test]
async fn concrete_forest_example_replays_every_step_on_the_kernel() {
    use semio_s_artifact_process_process3d_inferences::{replay_process, ProcessKernelReplay};
    use semio_framework_3d_brep_engine::BrepKernel;
    let scene = semio_s_artifact_process_process3d_model::snapshot::process_working_scene_from_snapshot(&parse_dsl(PROCESS_3D_CONCRETE_FOREST_EXAMPLE_TEXT).expect("parse concrete forest example"));
    let mut session = ProcessKernelReplay::new();
    let stock = replay_process(&mut session, &scene, Some(0)).expect("stock replays").expect("stock is solid");
    let stock_volume = session.kernel().volume(&stock).expect("stock volume");
    assert!((stock_volume - 14.0998).abs() < 1e-3, "stock volume {stock_volume}");
    let mut previous = stock_volume;
    for resolved in 1..=scene.steps.len() {
        let handle = replay_process(&mut session, &scene, Some(resolved)).unwrap_or_else(|error| panic!("step {} replays: {error}", scene.steps[resolved - 1].id)).expect("step leaves a solid");
        let volume = session.kernel().volume(&handle).expect("step volume");
        match scene.steps[resolved - 1].measure {
            ProcessMeasure::Attach { .. } => assert!(volume > previous + 1e-9, "step {} adds material ({previous} → {volume})", scene.steps[resolved - 1].id),
            _ => assert!(volume < previous - 1e-9, "step {} removes material ({previous} → {volume})", scene.steps[resolved - 1].id),
        }
        previous = volume;
    }
}

/// 🏭️ Rewrites the three shipped example fixtures from their authored scenes into `$SEMIO_PROCESS3D_FIXTURE_DIR` (`timber.dsl.semio`, `plate.dsl.semio`, `concrete-forest.dsl.semio`); run it with `--ignored` after changing a scene or the catalog.
#[test]
#[ignore = "regenerates the shipped fixtures"]
fn regenerate_example_fixtures() {
    let dir = std::path::PathBuf::from(std::env::var("SEMIO_PROCESS3D_FIXTURE_DIR").expect("SEMIO_PROCESS3D_FIXTURE_DIR names the output directory"));
    let plate = process_working_scene_to_snapshot(&drilled_plate_scene(), geometry_workshop());
    let timber = process_working_scene_to_snapshot(&timber_beam_joinery_scene(), geometry_workshop());
    let forest = process_working_scene_to_snapshot(&concrete_forest_scene(), geometry_workshop());
    for (name, document) in [("timber", timber), ("plate", plate), ("concrete-forest", forest)] {
        std::fs::write(dir.join(format!("{name}.dsl.semio")), print_dsl(&document)).expect("fixture written");
    }
}
//#endregion 🔖️FixtureRegeneration
