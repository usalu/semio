//! ⚖️ The editing and SQLite snapshot laws every catalog editor obeys, instantiated per composition owner by `editor_catalog_laws!` so each owner's test unit fits the local unit ceiling.

use ::semio_os_kernel::os_store::serialization::ArtifactStoreSnapshot as _;
use semio_os_kernel::os_store::{ArtifactDsl, ArtifactPack};
use semio_os_kernel::{ColdMutation, OpBinary, OpText};
use semio_framework_value_intrinsic::{DslValue, ToValue};
use semio_plugin::declarations::EditorSurfaceApp;
use semio_plugin::{artifact_app_laws, AppActionRegistry, AppDefinition, ArtifactEditor, EditorApp, InteractiveJobClassification, PluginApp};
use semio_s_artifact_stdio_contract::editing::{SnapshotEditingEditor, SNAPSHOT_EDIT_ACTION_IDS};

/// 🔖️ Independent coordinate text of one dialect: `kind@standard/subset`.
fn coordinate(dialect: &semio_framework::ArtifactDialect) -> String {
    format!("{}@{}/{}", dialect.artifact_kind, dialect.standard, dialect.subset)
}

/// 🌱️ The reference snapshot an editor births from its explicit reference producer.
fn reference_snapshot<E: ArtifactEditor>() -> E::Snapshot {
    E::reference_birth().expect("explicit reference snapshot producer")().expect("the reference snapshot births")
}

fn fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("../../🧫️fixtures/✏️editor-catalog/🔣️.json")).expect("neutral editor acceptance fixture")
}

fn snapshot_json<S: ToValue>(snapshot: &S) -> serde_json::Value {
    serde_json::from_str(&semio_framework_pack_json::to_json_string(&snapshot.to_value())).expect("independent snapshot oracle")
}

/// 🧭️ The first JSON path at which a typed snapshot decode disagrees with the source it was decoded from.
fn first_divergence(path: &str, left: &DslValue, right: &DslValue) -> Option<String> {
    match (left, right) {
        (DslValue::Object(l), DslValue::Object(r)) => {
            for (key, value) in l {
                match r.iter().find(|(other, _)| other == key) {
                    None => return Some(format!("{path}/{key} missing after decode: {}", format!("{value:?}").chars().take(200).collect::<String>())),
                    Some((_, other)) => if let Some(found) = first_divergence(&format!("{path}/{key}"), value, other) { return Some(found) },
                }
            }
            r.iter().find(|(key, _)| !l.iter().any(|(other, _)| other == key)).map(|(key, _)| format!("{path}/{key} added by decode"))
        }
        (DslValue::Array(l), DslValue::Array(r)) => {
            if l.len() != r.len() { return Some(format!("{path} len {} vs {}", l.len(), r.len())); }
            l.iter().zip(r).enumerate().find_map(|(i, (a, b))| first_divergence(&format!("{path}/{i}"), a, b))
        }
        (DslValue::Number(semio_framework_value_intrinsic::Number::Float(float)), DslValue::Number(semio_framework_value_intrinsic::Number::UInt(integer))) | (DslValue::Number(semio_framework_value_intrinsic::Number::UInt(integer)), DslValue::Number(semio_framework_value_intrinsic::Number::Float(float))) if *float == *integer as f64 => None,
        (DslValue::Number(semio_framework_value_intrinsic::Number::Float(float)), DslValue::Number(semio_framework_value_intrinsic::Number::Int(integer))) | (DslValue::Number(semio_framework_value_intrinsic::Number::Int(integer)), DslValue::Number(semio_framework_value_intrinsic::Number::Float(float))) if *float == *integer as f64 => None,
        _ if left == right => None,
        _ => Some(format!("{path}: {:.200} vs {:.200}", format!("{left:?}"), format!("{right:?}"))),
    }
}

fn assert_detail_routes(root: &serde_json::Value, app_id: &str) {
    let mut frontier = vec![root];
    let mut controls = 0;
    while let Some(node) = frontier.pop() {
        for binding in node["bindings"].as_array().unwrap() {
            let action = &binding["action"];
            if SNAPSHOT_EDIT_ACTION_IDS.contains(&action["name"].as_str().unwrap()) {
                assert_eq!(action["scope"].as_str(), Some(app_id), "visible detail controls must address their exact subset editor");
                controls += 1;
            }
        }
        frontier.extend(node["children"].as_array().unwrap());
    }
    assert!(controls > 0, "{app_id} must render usable detail controls");
}

pub(crate) async fn assert_editor<E: ArtifactEditor + SnapshotEditingEditor>(definition: AppDefinition, assembled: fn()) {
    assembled();
    let fixture = fixture();
    let details = fixture["detailsWindow"].as_str().unwrap();
    let details_kind = definition.window_kinds.iter().find(|kind| kind.id == details).unwrap_or_else(|| panic!("{} needs editable details", definition.id));
    let source = fixture["sourceWindow"].as_str().unwrap();
    assert!(definition.window_kinds.iter().any(|kind| kind.id == source && kind.body_key == semio_s_artifact_stdio_contract::editing::SNAPSHOT_SOURCE_BODY_KEY), "{} needs the source window beside its details", definition.id);
    for row in fixture["actions"].as_array().unwrap() {
        let id = row["id"].as_str().unwrap();
        let command = definition.commands.iter().find(|command| command.id == id).unwrap_or_else(|| panic!("{} has no app command {id}", definition.id));
        assert!(!details_kind.actions.iter().any(|action| action.id == id), "{} {id} edits the shared document, so it is an app command and never a details window action", definition.id);
        assert_eq!(command.semantics.execution.interactive_job, InteractiveJobClassification::Migrated, "{} {id}", definition.id);
        assert!(E::Command::TOOL_JOB_IDS.contains(&id), "{} has no retained {id}", definition.id);
        let source = serde_json::to_string(&row["arguments"]).unwrap();
        let args: DslValue = semio_framework_pack_json::from_json_str(&source, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("native action argument decoder");
        let native_json = semio_framework_pack_json::to_json_string(&args);
        assert_eq!(serde_json::from_str::<serde_json::Value>(&native_json).unwrap(), row["arguments"], "independent argument codec oracle {id}");
        let command = E::command_from_action(id, &mut Some(args.clone()), &mut None).unwrap_or_else(|error| panic!("{} cannot parse {id}: {error:?}", definition.id));
        assert_eq!(E::command_id(&command), id);
        let bytes = command.encode_op().expect("editor command encoding");
        let replay = E::Command::decode_op(&bytes).expect("editor command replay");
        assert_eq!(E::command_id(&replay), id);
        assert_eq!(replay.encode_op().unwrap(), bytes, "replay preserves every argument of {id}");
    }
    let mut caller = artifact_app_laws::OriginalFixtureCaller::admit().expect("closed fixture caller");
    let mut context = caller.context();
    let cx = &mut context;
    let registry = AppActionRegistry::from_definition(&definition);
    let mut app = semio_plugin::with_authoring_identity!(|identity| EditorSurfaceApp::<E>::with_registry(EditorApp::<E>::default(), registry, semio_os_kernel::ActorId(semio_os_kernel::LOCAL_ACTOR_ID.into()), semio_s_artifact_stdio_contract::testing::mounted_policy(), &mut identity).await.expect("the reference snapshot births"));
    let family = definition.id.strip_prefix("s.stdio.").unwrap().split('@').next().unwrap();
    let edits = &fixture["snapshotEdits"];
    let case = edits.get(&definition.id).or_else(|| edits.get(family)).unwrap_or_else(|| panic!("{} needs a meaningful edit fixture", definition.id));
    let base = reference_snapshot::<E>();
    let before = snapshot_json(&base);
    let schema_identity = |schema: &str| schema.trim_start_matches("s.").to_string();
    assert_eq!(before["schema"].as_str().map(schema_identity), Some(schema_identity(E::DOCUMENT_SCHEMA)), "{} edits the document schema of its own snapshot model", definition.id);
    for row in fixture["rejectedActions"].as_array().unwrap() {
        let arguments: DslValue = semio_framework_pack_json::from_json_str(&row["arguments"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let command = E::command_from_action(row["id"].as_str().unwrap(), &mut Some(arguments.clone()), &mut None).expect("invalid detail is still a well-formed command");
        assert!(artifact_app_laws::reduce_editor_command::<E>(&command, &base).is_err(), "{} direct command must protect schema identity", definition.id);
        assert_eq!(snapshot_json(&base), before, "{} refused direct command preserves its snapshot", definition.id);
    }
    let mut after = before.clone();
    let action_id = case.get("action").and_then(|action| action.as_str()).unwrap_or("setSnapshotValue");
    let path = case["path"].as_str().unwrap();
    if action_id == "insertSnapshotValue" {
        let parent = path.strip_suffix("/-").unwrap_or_else(|| panic!("{} insert fixture addresses the end of a list", definition.id));
        after.pointer_mut(parent).and_then(|list| list.as_array_mut()).unwrap_or_else(|| panic!("{} has no editable fixture list {parent}", definition.id)).push(case["value"].clone());
    } else {
        let unchanged_arguments = serde_json::json!({ "path": path, "value": before.pointer(path).expect("no-op fixture path") });
        let unchanged_arguments: DslValue = semio_framework_pack_json::from_json_str(&unchanged_arguments.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let unchanged_command = E::command_from_action("setSnapshotValue", &mut Some(unchanged_arguments.clone()), &mut None).unwrap();
        let unchanged_event = E::snapshot_edit_event(&unchanged_command).unwrap();
        assert!(E::snapshot_edit_is_admitted(unchanged_event, &base), "{} must admit unchanged field values", definition.id);
        let unchanged = artifact_app_laws::reduce_editor_command::<E>(&unchanged_command, &base).expect("unchanged field is a successful no-op");
        assert!(unchanged.artifact_mutations.is_empty(), "{} unchanged field must not create a history event", definition.id);
        *after.pointer_mut(path).unwrap_or_else(|| panic!("{} has no editable fixture path {path}", definition.id)) = case["value"].clone();
    }
    assert_ne!(before, after, "{} fixture must change a real detail", definition.id);
    let arguments = serde_json::json!({ "path": path, "value": case["value"] });
    let arguments: DslValue = semio_framework_pack_json::from_json_str(&arguments.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let command = E::command_from_action(action_id, &mut Some(arguments.clone()), &mut None).expect("typed detail command");
    let event = E::snapshot_edit_event(&command).expect("detail event is routed");
    assert!(E::snapshot_edit_is_admitted(event, &base), "{} initial document must admit a detail edit", definition.id);
    let emit = artifact_app_laws::reduce_editor_command::<E>(&command, &base).expect("direct detail reducer accepts valid fixture");
    assert!(!emit.artifact_mutations.is_empty(), "{} must publish an artifact event", definition.id);
    let mut projected = base.clone();
    let mut inverses = Vec::new();
    for mutation in emit.artifact_mutations {
        let binary = mutation.encode_op().expect("native mutation binary encoding");
        assert_eq!(E::Mutation::decode_op(&binary).expect("native mutation binary replay").encode_op().unwrap(), binary);
        assert_eq!(E::Mutation::parse_op(&mutation.print_op()).expect("native mutation text replay").encode_op().unwrap(), binary);
        inverses.push(mutation.inverse(&projected).expect("valid native detail inverse"));
        projected = semio_os_kernel::apply_diff_cold(mutation.diff(&projected).diff(), &projected).expect("native detail diff applies");
    }
    assert_eq!(snapshot_json(&projected), after, "{} native event must preserve every other detail", definition.id);
    for mutations in inverses.into_iter().rev() {
        for mutation in mutations {
            projected = semio_os_kernel::apply_diff_cold(mutation.diff(&projected).diff(), &projected).expect("native inverse applies");
        }
    }
    assert_eq!(snapshot_json(&projected), before, "{} inverse restores the complete snapshot", definition.id);
    app.bind_instance_id(artifact_app_laws::meta("local").instance_id).await;
    for locale in [semio_ui_locale::Locale::En, semio_ui_locale::Locale::De] {
        let view = semio_plugin::ViewModel {
            active_mode_id: Some(definition.default_mode_id.clone()),
            active_window_kind_id: Some(details.into()),
            window_id: Some("editor-catalog-details".into()),
            focused_window_id: Some("editor-catalog-details".into()),
            window_instances: vec![semio_framework::ViewWindowInstance { id: "editor-catalog-details".into(), window_kind_id: details.into() }],
            locale,
            ..semio_plugin::ViewModel::new(locale, semio_ui_locale::Terminology::Native)
        };
        let projection = artifact_app_laws::render_registered_fixture_app(&mut app, semio_s_artifact_stdio_contract::editing::SNAPSHOT_DETAILS_BODY_KEY, &view, cx).await.expect("real localized details render");
        assert_detail_routes(&serde_json::from_str(&projection).unwrap(), &definition.id);
    }
    let address = semio_framework::manifest::CommandAddress { owner: semio_framework::manifest::CommandOwnerAddress::App { plugin_id: "stdio".into(), app_id: definition.id.clone() }, command_id: action_id.into() };
    semio_plugin::with_authoring_identity!(|identity| artifact_app_laws::dispatch_command_fixture_on_original(&mut app, &address, &mut Some(arguments), &mut None, Some(&definition.default_mode_id), &artifact_app_laws::meta("local"), &mut identity, cx).await).expect("app-addressed detail command");
    semio_plugin::with_authoring_identity!(|identity| artifact_app_laws::settle_registered_typed_operation(&mut app, 1, semio_s_artifact_stdio_contract::testing::mounted_policy(), &mut identity, cx).await).expect("detail command publishes");
    assert_eq!(snapshot_json(&app.snapshot().unwrap()), after, "{} addressed command changes persisted details", definition.id);
    semio_plugin::with_authoring_identity!(|identity| artifact_app_laws::settle_history_verb(&mut app, "undo", 1, semio_s_artifact_stdio_contract::testing::mounted_policy(), &mut identity, cx).await);
    assert_eq!(snapshot_json(&app.snapshot().unwrap()), before, "{} undo restores every detail", definition.id);
    semio_plugin::with_authoring_identity!(|identity| artifact_app_laws::settle_history_verb(&mut app, "redo", 1, semio_s_artifact_stdio_contract::testing::mounted_policy(), &mut identity, cx).await);
    assert_eq!(snapshot_json(&app.snapshot().unwrap()), after, "{} redo restores the complete edit", definition.id);
    let saved = app.snapshot().unwrap().encode_pack();
    let reopened = E::Snapshot::decode_pack(&saved).expect("saved artifact reopens");
    assert_eq!(snapshot_json(&reopened), after, "{} saved artifact preserves every edited detail", definition.id);
    let source = semio_s_artifact_stdio_contract::editing::snapshot_edit_source(&reopened);
    let source_reopened = match semio_s_artifact_stdio_contract::editing::snapshot_from_edit_source::<E::Snapshot>(&source) {
        Ok(snapshot) => snapshot,
        Err(error) => {
            let original: DslValue = semio_framework_pack_json::from_json_str(&source, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
            let decoded = <E::Snapshot as semio_framework_value_intrinsic::FromValue>::from_value(original.clone()).map(|snapshot| snapshot.to_value());
            panic!("{} complete editable source reopens: {error:?}; first typed divergence {:?}", definition.id, decoded.as_ref().map(|decoded| first_divergence("", &original, decoded)));
        }
    };
    assert_eq!(snapshot_json(&source_reopened), after, "{} editable source preserves every saved detail", definition.id);
    artifact_app_laws::close_registered_fixture_app(&mut app, semio_s_artifact_stdio_contract::testing::mounted_policy(), cx).expect("fixture closes");
    assert!(app.close_terminal_is_empty(), "{} closes every retained factory", definition.id);
    let fuel = context.fuel_remaining();
    drop(context);
    caller.retire(fuel).expect("fixture caller pays its terminal retirement");
}

/// 🗄️ Confirms each public exported file through SQLite independently of its native provider.
fn independent_sqlite_catalog_file(bytes: &[u8], native: &semio_framework::ArtifactDialect, encoding: &str) {
    use std::io::Write;
    use std::process::{Command, Stdio};
    let law: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/✏️editor-catalog/🪶️sqlite/🔣️.json")).expect("neutral physical SQLite contract");
    let script = r#"import{Database}from'bun:sqlite';const db=Database.deserialize(new Uint8Array(await Bun.stdin.arrayBuffer()));try{console.log(JSON.stringify({integrity:db.query('PRAGMA integrity_check').all(),foreignKeys:db.query('PRAGMA foreign_key_check').all(),metadata:db.query('SELECT artifact_kind,standard,subset,schema_version,native_encoding FROM semio_snapshot ORDER BY id').all(),domainTables:db.query("SELECT name FROM sqlite_schema WHERE type='table' AND name NOT IN ('semio_snapshot','sqlite_sequence') ORDER BY name").all()}));}finally{db.close();}"#;
    let mut child = Command::new("bun").args(["-e", script]).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().expect("independent SQLite reader");
    child.stdin.take().unwrap().write_all(bytes).expect("physical exported file sent to independent reader");
    let output = child.wait_with_output().expect("independent SQLite reader completion");
    assert!(output.status.success(), "{} independent SQLite reader: {}", coordinate(&native), String::from_utf8_lossy(&output.stderr));
    let actual: serde_json::Value = serde_json::from_slice(&output.stdout).expect("independent physical SQLite evidence");
    assert_eq!(actual["integrity"], law["integrity"]);
    assert_eq!(actual["foreignKeys"], law["foreignKeys"]);
    assert_eq!(actual["metadata"], serde_json::json!([{"artifact_kind":native.artifact_kind,"standard":native.standard,"subset":native.subset,"schema_version":law["schemaVersion"],"native_encoding":encoding}]));
    let tables = actual["domainTables"].as_array().unwrap();
    assert!(tables.len() >= law["minimumDomainTables"].as_u64().unwrap() as usize, "{} must expose authored domain tables", coordinate(&native));
}

pub(crate) async fn assert_sqlite_snapshot_editor<E: ArtifactEditor>(assembled: fn()) where E::Snapshot: ArtifactDsl {
    use semio_os_kernel::io::io_mechanism::{io_entries, io_identify, io_route};
    use semio_framework::io_schema::{Confidence, IoFidelity, IoPayload, SQLITE_SNAPSHOT};
    assembled();
    let native: semio_framework::ArtifactDialect = E::DIALECT.into();
    let sqlite = SQLITE_SNAPSHOT.into();
    let entries = io_entries();
    assert!(E::Snapshot::sqlite_snapshot_codec().is_some(), "every shipped artifact snapshot must declare a semantic SQLite owner: {}", coordinate(&native));
    assert!(entries.iter().any(|entry| entry.from == native && entry.into == sqlite && entry.fidelity == IoFidelity::Exact));
    assert!(entries.iter().any(|entry| entry.from == sqlite && entry.into == native && entry.fidelity == IoFidelity::Exact));
    let export = io_route(&native, &sqlite, 1).await.expect("shipped editor SQLite export route").value;
    let import = io_route(&sqlite, &native, 1).await.expect("shipped editor SQLite import route").value;
    let snapshot = reference_snapshot::<E>();
    let original = snapshot_json(&snapshot);
    for payload in [IoPayload::Binary(snapshot.encode_pack()), IoPayload::Text(snapshot.print_dsl())] {
        let database = semio_s_artifact_stdio_contract::testing::io_run(&export, payload.clone(), Default::default(), &mut |_| true).await.expect("shipped editor SQLite export").value;
        let IoPayload::Binary(bytes) = &database else { panic!("SQLite snapshot file is binary") };
        assert!(bytes.starts_with(b"SQLite format 3\0"), "snapshot export must be a SQLite file");
        independent_sqlite_catalog_file(bytes, &native, match &payload { IoPayload::Binary(_) => "binary", IoPayload::Text(_) => "text" });
        assert_eq!(io_identify(&database).await, vec![(sqlite.clone(), Confidence::High)]);
        let restored = semio_s_artifact_stdio_contract::testing::io_run(&import, database, Default::default(), &mut |_| true).await.expect("shipped editor SQLite import").value;
        assert_eq!(restored, payload);
        let decoded = match restored {
            IoPayload::Binary(bytes) => E::Snapshot::decode_pack(&bytes).expect("restored native pack"),
            IoPayload::Text(text) => E::Snapshot::parse_dsl(&text).expect("restored native DSL"),
        };
        assert_eq!(snapshot_json(&decoded), original, "independent snapshot oracle for {}", coordinate(&native));
    }
}

/// 🏭️ Instantiates both laws for each editor of one composition owner, assembling only the listed stdio packages once.
macro_rules! editor_catalog_laws {
    ([$($plugin:ident),+] $(($name:ident, $sqlite_name:ident, $editor:ty, $definition:path)),+ $(,)?) => {
        fn assembled() {
            static ASSEMBLED: std::sync::OnceLock<()> = std::sync::OnceLock::new();
            ASSEMBLED.get_or_init(|| { $($plugin::plugin().expect(concat!(stringify!($plugin), " assembles"));)+ });
        }
        $(#[semio_framework_async_macros::async_test] async fn $name() { laws::assert_editor::<$editor>($definition(), assembled).await; })+
        $(#[semio_framework_async_macros::async_test] async fn $sqlite_name() { laws::assert_sqlite_snapshot_editor::<$editor>(assembled).await; })+
    };
}
