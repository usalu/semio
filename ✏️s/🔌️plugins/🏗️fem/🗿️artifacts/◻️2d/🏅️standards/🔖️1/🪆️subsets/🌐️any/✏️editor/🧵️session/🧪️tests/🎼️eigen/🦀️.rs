use super::*;
use semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer;
use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::{
    snapshot::Fem2dSnapshotValue,
    structure::{FEM_2D_SCHEMA, FemDof, FemLoadCase, FemSection, FemSupport},
};
use semio_s_artifact_fem_2d_mutations::standards::v1::subsets::any::schema::mutations::Fem2dMutation;
use semio_s_fem_material::planar::FemMaterialValue;
use semio_s_fem_node::planar::FemNodeValue;
use semio_s_fem_test_support::OriginalNumericalFixture;

const GRANT: RetainedCloneGrant = RetainedCloneGrant {
    maximum_items: 4096, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 4 << 20,
    maximum_release_bytes: 1 << 20, maximum_depth: 128,
};

fn cantilever(fixture: &serde_json::Value) -> Fem2dSnapshot {
    let n = |key: &str| fixture[key].as_f64().unwrap();
    let model = Fem2dSnapshotValue {
        nodes: vec![
            FemNodeValue { id: "root".into(), x: 0.0, y: 0.0 },
            FemNodeValue { id: "tip".into(), x: n("length"), y: 0.0 },
        ],
        elements: vec![FemElement::Beam {
            id: "beam".into(), start: "root".into(), end: "tip".into(),
            material_id: "steel".into(), section_id: "section".into(),
        }],
        materials: vec![FemMaterialValue {
            id: "steel".into(), name: "Steel".into(), e: n("youngsModulus"), nu: 0.3, rho: n("density"),
        }],
        sections: vec![FemSection {
            id: "section".into(), name: "Section".into(), area: n("area"), iy: n("inertia"),
        }],
        supports: vec![FemSupport {
            id: "fixed".into(), node_id: "root".into(), fixed: vec![FemDof::Tx, FemDof::Ty, FemDof::Rz],
        }],
        load_cases: vec![FemLoadCase {
            id: "compression".into(), name: "Compression".into(), self_weight: false,
            loads: vec![FemLoad::Nodal {
                id: "load".into(), node_id: "tip".into(), dof: FemDof::Tx, value: -n("compression"),
            }],
        }],
        ..Default::default()
    };
    Fem2dSnapshot::from_reference(model).expect("persistent cantilever fixture")
}

/// 🎻️ Drives the retained editor stages over `snapshot` for `family` to completion, asserts the converged shape of a solved mode, closes every owner and returns the eigenvalue and the typed outcome.
async fn mounted_result(snapshot: Fem2dSnapshot, family: ResultMode) -> (Option<f64>, semio_s_fem_analyses::EigenOutcome) {
    let envelope = store::os_store::document_materialize::create_document_envelope::<Fem2dSnapshot, Fem2dMutation>(
        FEM_2D_SCHEMA, "cantilever", snapshot, None,
        &ArtifactPackGenesisProducer,
    );
    let mut document = store::ArtifactStore::<Fem2dSnapshot, Fem2dMutation>::new::<ArtifactPackGenesisProducer>(
        envelope, protocol::ActorId(protocol::LOCAL_ACTOR_ID.into()),
    ).await.expect("original cantilever store");
    document.install_document_store_owners_exact(
        store::os_store::document_store_owners::funded_bounded_artifact_store_owners::<Fem2dSnapshot, Fem2dMutation>().unwrap(),
    ).unwrap_or_else(|(error, _)| panic!("{error}"));
    let identity = MountedIdentity {
        app_instance_id: 1, base_revision: semio_framework_job::RevisionId(7),
        generation: semio_framework_job::Generation(document.generation()),
        canonical_base_revision: document.content_revision(),
        operation: OperationId(9876), job: 9876,
    };
    let read = document.snapshot_read().expect("original model snapshot");
    let mut model = MountedModelBuild::new(None);
    assert!((0..4_096).any(|_| model.step_one(&read).expect("mount cantilever model")));
    let model = model.take_complete().expect("model owner");
    let mut session = MountedState::new(identity, read, 64);
    session.family = family;
    session.source = (family == ResultMode::Buckling).then_some(ResolvedResultSource::LoadCase(0));
    session.stage = MountedStage::PrepareAssembly;
    session.visual_dirty = false;
    session.assembly_build = Some(AssemblyJobConstruction::new_mounted(model, identity.operation(identity.operation, identity.generation), 1));
    let mut original = OriginalNumericalFixture::new(identity.operation(identity.operation, identity.generation));
    for _ in 0..200_000 {
        if session.stage == MountedStage::CommitReady { break; }
        let step = original.turn(GRANT, 128, u64::MAX, |cx| session.step(cx)).expect("mounted numerical turn");
        if let JobStep::Failed(detail) = step {
            panic!("eigen run failed: {}", String::from_utf8_lossy(&detail));
        }
    }
    assert_eq!(session.stage, MountedStage::CommitReady);
    let outcome = session.eigen_outcome;
    if outcome == semio_s_fem_analyses::EigenOutcome::Solved { assert!(session.visual.converged && session.mode_shape_peak > 0.0); }
    let eigenvalue = session.eigenvalue;
    let mut disposer = semio_plugin::bounded_document_store_disposer::<Fem2dSnapshot, Fem2dMutation>();
    let grant = RetainedCloneGrant { maximum_items: 1, ..GRANT };
    for _ in 0..32_768 {
        if session.terminal_is_empty() && disposer.terminal_is_empty(&document) { break; }
        if !session.terminal_is_empty() {
            let mut demand = RetirementDemand {
                copy_bytes: SESSION_CLOSE_COPY_BYTES, release_bytes: SESSION_CLOSE_RELEASE_BYTES,
                depth: SESSION_CLOSE_DEPTH, ..Default::default()
            };
            session.child_close_demands(&mut demand).expect("session close quote");
            let step = original.turn(grant, 128, u64::MAX, |cx| {
                Ok(semio_plugin::app::original_lifecycle_step(cx, grant, demand, |cx, grant| {
                    let step = session.close_step(cx, grant)?;
                    Ok((step, session.terminal_is_empty()))
                }).expect("mounted eigen close"))
            }).expect("original close turn");
            if !session.terminal_is_empty() && !matches!(step, PluginLifecycleStep::AwaitingInput { .. }) {
                continue;
            }
        }
        if !disposer.terminal_is_empty(&document) {
            let demand = disposer.retirement_demands(&document, grant.maximum_release_bytes).expect("store close demands");
            original.turn(grant, 128, u64::MAX, |cx| {
                Ok(semio_plugin::app::original_lifecycle_effect_step(cx, grant, demand, |_, effect| {
                    let step = disposer.close_step(&mut document, effect)?;
                    Ok((step, disposer.terminal_is_empty(&document)))
                }).expect("store retirement"))
            }).expect("original store close turn");
        }
    }
    assert!(session.terminal_is_empty());
    assert!(disposer.terminal_is_empty(&document));
    original.finish();
    (eigenvalue, outcome)
}

/// 🎻️ Drives the retained editor stages to completion and returns the solved eigenvalue.
async fn mounted_eigenvalue(snapshot: Fem2dSnapshot, family: ResultMode) -> f64 {
    mounted_result(snapshot, family).await.0.expect("solved eigenvalue")
}

/// 🎻️ The retained editor stages preserve the independent modal and buckling eigenvalues.
#[semio_framework_async_macros::async_test]
async fn mounted_eigenvalues_match_the_independent_cantilever() {
    let law: serde_json::Value = serde_json::from_str(include_str!(
        "../../../../../../../../../../../../🔨️modules/🏗️fem/⚙️engine/🧮️analyses/🧩️assembly/🧪️tests/🧫️fixtures/🎼️secondary-matrix/🔣️.json"
    )).expect("cantilever eigen law");
    for (family, expected) in [(ResultMode::Modal, "modalHz"), (ResultMode::Buckling, "bucklingFactor")] {
        let eigenvalue = mounted_eigenvalue(cantilever(&law), family).await;
        let observed = if family == ResultMode::Modal { eigenvalue.sqrt() / std::f64::consts::TAU } else { eigenvalue };
        let expected = law[expected].as_f64().unwrap();
        assert!((observed / expected - 1.0).abs() < 1e-7, "{observed} vs {expected}");
    }
}

/// 📐️ A chain of 2D beams along x carrying a unit axial compression, supported like the named Euler column of the language-agnostic vector `euler-columns`.
fn column(vector: &serde_json::Value, column: &serde_json::Value, load: f64) -> Fem2dSnapshot {
    let number = |value: &serde_json::Value| value.as_f64().unwrap();
    let elements = column["elements"].as_u64().unwrap() as usize;
    let length = number(&column["length"]);
    let head = format!("n{elements}");
    let supports = if column["name"] == "pinned-pinned" {
        vec![FemSupport { id: "base".into(), node_id: "n0".into(), fixed: vec![FemDof::Tx, FemDof::Ty] }, FemSupport { id: "head".into(), node_id: head.clone(), fixed: vec![FemDof::Ty] }]
    } else {
        vec![FemSupport { id: "base".into(), node_id: "n0".into(), fixed: vec![FemDof::Tx, FemDof::Ty, FemDof::Rz] }]
    };
    let model = Fem2dSnapshotValue {
        nodes: (0..=elements).map(|index| FemNodeValue { id: format!("n{index}"), x: length * index as f64 / elements as f64, y: 0.0 }).collect(),
        elements: (0..elements).map(|index| FemElement::Beam { id: format!("b{index}"), start: format!("n{index}"), end: format!("n{}", index + 1), material_id: "steel".into(), section_id: "section".into() }).collect(),
        materials: vec![FemMaterialValue { id: "steel".into(), name: "Steel".into(), e: number(&vector["youngsModulus"]), nu: 0.3, rho: 7850.0 }],
        sections: vec![FemSection { id: "section".into(), name: "Section".into(), area: 0.004416, iy: number(&column["inertia"]) }],
        supports,
        load_cases: vec![FemLoadCase { id: "compression".into(), name: "Compression".into(), self_weight: false, loads: vec![FemLoad::Nodal { id: "load".into(), node_id: head, dof: FemDof::Tx, value: load }] }],
        ..Default::default()
    };
    Fem2dSnapshot::from_reference(model).expect("persistent euler column")
}

/// 📐️ The retained editor stages land on the Euler load of the language-agnostic vector `euler-columns` (closed form `π²EI/(KL)²`, cross-checked by the stdlib script beside it) for an eight beam pinned-pinned and fixed-free column.
#[semio_framework_async_macros::async_test]
async fn mounted_buckling_factors_match_the_euler_column_vector() {
    let vector: serde_json::Value = serde_json::from_str(include_str!(
        "../../../../../../../../../🧊️3d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🧵️session/🎞️visual-job/🧪️tests/🧫️fixtures/📐️euler-columns/🔣️.json"
    )).expect("euler column vector");
    for entry in vector["columns"].as_array().unwrap() {
        let length = entry["length"].as_f64().unwrap();
        let euler = std::f64::consts::PI.powi(2) * vector["youngsModulus"].as_f64().unwrap() * entry["inertia"].as_f64().unwrap() / (entry["effectiveLengthFactor"].as_f64().unwrap() * length).powi(2);
        let found = mounted_eigenvalue(column(&vector, entry, -1.0), ResultMode::Buckling).await;
        let tolerance = vector["toleranceRelative"].as_f64().unwrap();
        assert!((found - euler).abs() / euler < tolerance, "{}: factor {found} against the closed form {euler}", entry["name"]);
    }
}

/// 🧭️ LAW: the retained editor stages tell the typed outcomes apart on a real beam column: compressed it solves, the same column in tension is tension dominated, and an unloaded one has no load; each unsolved outcome ends the job as a finished typed result, never as a fault.
#[semio_framework_async_macros::async_test]
async fn mounted_columns_report_their_typed_outcome() {
    use semio_s_fem_analyses::EigenOutcome;
    let vector: serde_json::Value = serde_json::from_str(include_str!(
        "../../../../../../../../../🧊️3d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🧵️session/🎞️visual-job/🧪️tests/🧫️fixtures/📐️euler-columns/🔣️.json"
    )).expect("euler column vector");
    let entry = &vector["columns"][0];
    assert_eq!(mounted_result(column(&vector, entry, -1.0), ResultMode::Buckling).await.1, EigenOutcome::Solved);
    assert_eq!(mounted_result(column(&vector, entry, 1.0), ResultMode::Buckling).await.1, EigenOutcome::TensionDominated);
    assert_eq!(mounted_result(column(&vector, entry, 0.0), ResultMode::Buckling).await.1, EigenOutcome::NoLoad);
}
