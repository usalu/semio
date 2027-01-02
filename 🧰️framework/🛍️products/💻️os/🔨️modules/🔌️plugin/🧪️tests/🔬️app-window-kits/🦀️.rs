use semio_plugin_interaction::{UiAssemblyResult, ui_assembly_error};
use semio_framework::{IconName, ViewModel, WindowKindDefinition};
use semio_ui_contract::{BuiltNode, Component, Label, RowActionPlacement, SurfaceKind, Trigger, UiMapBuilder, UiText, UiValue, UI_TEXT_MAX_BYTES};
use semio_ui_locale::{Locale, LocalizedLabel, Terminology};
use serde_json::Value;
#[cfg(any(test, feature = "artifact-app-testing"))]
use semio_framework::{ActionKind, TreeWindowRequest};
#[cfg(any(test, feature = "artifact-app-testing"))]
use semio_ui_contract::TREE_WINDOW_BODY_NODE_BUDGET;
#[cfg(test)]
use semio_plugin_testing_laws::artifact_app_laws;
#[cfg(test)]
use semio_plugin_window_kits_rich::document_kit::{DocumentPage, DocumentView, DocumentWindowKit, EditableDocumentPage, EditableDocumentView};
#[cfg(test)]
use semio_plugin_window_kits::image_kit::{ImageView, ImageWindowKit};
#[cfg(test)]
use semio_plugin_window_kits::media_kit::{MEDIA_PLAYBACK_OUTPUT_PORT, MEDIA_TRANSPORT_EXTENSION_ID, MediaCapabilityStatus, MediaKind, MediaResource, MediaView, MediaWindowKit};
#[cfg(test)]
use semio_plugin_window_kits::mesh_kit::{MeshView, MeshWindowKit};
#[cfg(test)]
use semio_plugin_window_kits_rich::table_kit::{EditableTableCell, TableView, TableWindowKit, WindowedEditableTableCell, editable_table_window_row, editable_table_window_row_at, row_action, row_target, table_column_window_key, table_window_row};
#[cfg(test)]
use semio_plugin_window_kits::text_kit::{TextEditView, TextView, TextWindowKit};
#[cfg(test)]
use semio_plugin_window_kits_rich::tree_kit::{EditableTreeNode, TREE_WINDOW_BODY_ITEM_BUDGET, TREE_WINDOW_DEFAULT_ROWS, TREE_WINDOW_FIXED_NODE_ITEMS, TreeNodeView, TreeView, TreeWindowKit, TreeWindows};
use semio_plugin_window_kits::*;
mod window_kits_tests {
    use super::*;

    async fn label_en_de(label: &LocalizedLabel) -> (String, String) {
        (label.resolve(Terminology::Native, Locale::En).to_string(), label.resolve(Terminology::Native, Locale::De).to_string())
    }

    #[semio_framework_async_macros::async_test]
    async fn kind_ids_match_the_frozen_table() {
        assert_eq!(TextWindowKit::KIND_ID, "framework.window.text");
        assert_eq!(TableWindowKit::KIND_ID, "framework.window.table");
        assert_eq!(TreeWindowKit::KIND_ID, "framework.window.tree");
        assert_eq!(ImageWindowKit::KIND_ID, "framework.window.image");
        assert_eq!(MeshWindowKit::KIND_ID, "framework.window.mesh");
        assert_eq!(DocumentWindowKit::KIND_ID, "framework.window.document");
        assert_eq!(MediaWindowKit::KIND_ID, "framework.window.media");
    }

    #[semio_framework_async_macros::async_test]
    async fn window_kind_ids_and_labels_are_non_empty_and_id_matches_definition() {
        for (kind_id, def) in [
            (TextWindowKit::KIND_ID, TextWindowKit::window_kind()),
            (TableWindowKit::KIND_ID, TableWindowKit::window_kind()),
            (TreeWindowKit::KIND_ID, TreeWindowKit::window_kind()),
            (ImageWindowKit::KIND_ID, ImageWindowKit::window_kind()),
            (MeshWindowKit::KIND_ID, MeshWindowKit::window_kind()),
            (DocumentWindowKit::KIND_ID, DocumentWindowKit::window_kind()),
            (MediaWindowKit::KIND_ID, MediaWindowKit::window_kind()),
        ] {
            assert_eq!(def.id, kind_id);
            assert!(def.actions.is_empty(), "read-only {kind_id} must declare no actions");
            let (en, de) = label_en_de(&def.label).await;
            assert!(!en.is_empty() && !de.is_empty(), "{kind_id} label must have both en and de");
        }
    }

    #[semio_framework_async_macros::async_test]
    async fn en_de_labels_differ_except_text() {
        let (text_en, text_de) = label_en_de(&TextWindowKit::window_kind().label).await;
        assert_eq!(text_en, "Text");
        assert_eq!(text_de, "Text");

        let (table_en, table_de) = label_en_de(&TableWindowKit::window_kind().label).await;
        assert_eq!(table_en, "Table");
        assert_eq!(table_de, "Tabelle");
        assert_ne!(table_en, table_de);

        let (tree_en, tree_de) = label_en_de(&TreeWindowKit::window_kind().label).await;
        assert_eq!(tree_en, "Tree");
        assert_eq!(tree_de, "Baum");
        assert_ne!(tree_en, tree_de);

        let (image_en, image_de) = label_en_de(&ImageWindowKit::window_kind().label).await;
        assert_eq!(image_en, "Image");
        assert_eq!(image_de, "Bild");
        assert_ne!(image_en, image_de);

        let (mesh_en, mesh_de) = label_en_de(&MeshWindowKit::window_kind().label).await;
        assert_eq!(mesh_en, "Mesh");
        assert_eq!(mesh_de, "Netz");
        assert_ne!(mesh_en, mesh_de);

        let (document_en, document_de) = label_en_de(&DocumentWindowKit::window_kind().label).await;
        assert_eq!(document_en, "Artifact");
        assert_eq!(document_de, "Artefakt");
        assert_ne!(document_en, document_de);

        let (media_en, media_de) = label_en_de(&MediaWindowKit::window_kind().label).await;
        assert_eq!(media_en, "Media");
        assert_eq!(media_de, "Medien");
        assert_ne!(media_en, media_de);
    }

    #[semio_framework_async_macros::async_test]
    async fn editable_variants_declare_exactly_their_frozen_command_id() {
        let cases: [(&str, WindowKindDefinition); 6] = [
            ("textEdit", TextWindowKit::editable_window_kind()),
            ("set-cell", TableWindowKit::editable_window_kind()),
            ("set-node", TreeWindowKit::editable_window_kind()),
            ("set-pixel-region", ImageWindowKit::editable_window_kind()),
            ("set-vertex", MeshWindowKit::editable_window_kind()),
            ("set-page", DocumentWindowKit::editable_window_kind()),
        ];
        for (command_id, def) in cases {
            assert_eq!(def.actions.len(), 1, "{command_id} editable kind must declare exactly one action");
            assert_eq!(def.actions[0].id, command_id);
            assert_eq!(def.actions[0].kind, ActionKind::Mutation);
            assert_eq!(def.actions[0].semantics.execution.interactive_job, semio_framework::InteractiveJobClassification::Migrated);
        }
        assert!(MediaWindowKit::editable_window_kind().actions.is_empty(), "media transport state is host-local and never an artifact mutation");
    }

    /// ⚖️ LAW (explicit-draft policy, audit F-5): an editable text window is an explicit draft of the kit's `textEdit` verb —
    /// never live whole-text typing — carrying the draft's starting revision and the kit's own localized copy in each locale.
    #[semio_framework_async_macros::async_test]
    async fn text_kit_renders_an_editable_window_as_an_explicit_draft() {
        for (locale, apply, discard) in [(Locale::En, "Apply", "Discard"), (Locale::De, "Anwenden", "Verwerfen")] {
            let view = TextEditView {
                surface_id: TextWindowKit::KIND_ID.into(),
                text: "hello world".into(),
                language: Some("markdown".into()),
                revision: Some("r1".into()),
                publication_revision: semio_ui_contract::UiPublicationRevision(u64::MAX),
            };
            let node = TextWindowKit::render_editable(&view, locale).expect("bounded fixture");
            let Component::Surface(props) = node.component else { panic!("expected Surface") };
            let mut scene: semio_ui_scene::TextEditorScene = semio_ui_scene::decode(&props).expect("text editor scene");
            for carrier in &node.children {
                assert!(semio_ui_scene::SceneDoc::merge_lane(&mut scene, carrier.key.as_str(), semio_plugin_testing_instance_laws::built_carrier_text(carrier)));
            }
            assert_eq!((scene.buffer.as_str(), scene.language.as_deref()), ("hello world", Some("markdown")));
            let settings: serde_json::Value = serde_json::from_str(scene.settings_json.as_deref().expect("draft settings")).expect("settings json");
            assert_eq!(
                (settings["readOnly"].as_bool(), settings["commit"].as_str(), settings["editAction"].as_str(), settings["editArgument"].as_str()),
                (Some(false), Some("explicit"), Some(TextWindowKit::EDIT_ACTION_ID), Some(TextWindowKit::TEXT_ARGUMENT))
            );
            assert_eq!(settings["editArguments"], serde_json::json!({ "revision": "r1" }));
            assert_eq!(settings["publicationRevision"], u64::MAX.to_string());
            assert_eq!((settings["applyLabel"].as_str(), settings["discardLabel"].as_str()), (Some(apply), Some(discard)), "{locale:?}");
            for key in ["conflictLabel", "applyingLabel", "cancelLabel", "failedLabel", "syntaxErrorLabel", "validationErrorLabel", "pathLabel", "lineLabel", "columnLabel"] {
                assert!(settings[key].as_str().is_some_and(|label| !label.is_empty()), "{key} in {locale:?}");
            }
        }
        let view = TextEditView { surface_id: "s".into(), text: String::new(), language: None, revision: None, publication_revision: semio_ui_contract::UiPublicationRevision(7) };
        let node = TextWindowKit::render_editable(&view, Locale::En).expect("bounded fixture");
        let Component::Surface(props) = node.component else { panic!("expected Surface") };
        let mut scene: semio_ui_scene::TextEditorScene = semio_ui_scene::decode(&props).expect("text editor scene");
        for carrier in &node.children {
            assert!(semio_ui_scene::SceneDoc::merge_lane(&mut scene, carrier.key.as_str(), semio_plugin_testing_instance_laws::built_carrier_text(carrier)));
        }
        let settings: serde_json::Value = serde_json::from_str(scene.settings_json.as_deref().expect("draft settings")).expect("settings json");
        assert!(settings.get("editArguments").is_none(), "no revision, no arguments");
        assert_eq!(settings["publicationRevision"], "7");
    }

    #[semio_framework_async_macros::async_test]
    async fn text_kit_read_only_stamps_settings_json() {
        let view = TextView { text: "x".into(), language: None };
        let node = TextWindowKit::render(&view, Locale::En).expect("bounded fixture");
        let Component::Surface(props) = node.component else { panic!("expected Surface") };
        let expected = semio_ui_scene::TextEditorScene {
            buffer: "x".into(),
            lanes: Vec::new(),
            language: None,
            selection_json: None,
            tokens_json: None,
            diagnostics_json: None,
            completions_json: None,
            overlays_json: None,
            occurrences_json: None,
            placeholders_json: None,
            extra_carets_json: None,
            selectable_spans_json: None,
            settings_json: Some("{\"readOnly\":true}".to_string()),
            camera_json: None,
            hover_json: None,
            newline_gates_json: None,
            rename_json: None,
        };
        let (spine, _) = semio_ui_scene::SceneDoc::split_lanes(&expected);
        assert_eq!(props, semio_ui_scene::encode(SurfaceKind::TextEditor, &spine).expect("bounded fixture"));
    }

    #[semio_framework_async_macros::async_test]
    async fn table_kit_renders_columns_and_rows_json() {
        let view = TableView { columns: vec!["a".into(), "b".into()], rows: vec![vec!["1".into(), "2".into()]] };
        let node = TableWindowKit::render(&view, Locale::En).expect("bounded fixture");
        let Component::Surface(props) = &node.component else { panic!("expected Surface") };
        let mut scene: semio_ui_scene::TableScene = semio_ui_scene::decode(props).expect("table scene");
        for carrier in &node.children {
            assert!(semio_ui_scene::SceneDoc::merge_lane(&mut scene, carrier.key.as_str(), semio_plugin_testing_instance_laws::built_carrier_text(carrier)));
        }
        assert_eq!(scene.columns_json, r#"[{"id":"0","label":"a"},{"id":"1","label":"b"}]"#);
        assert_eq!(scene.rows_json, r#"[{"0":"1","1":"2","id":"0"}]"#);
    }

    #[semio_framework_async_macros::async_test]
    async fn selectable_table_kit_scopes_its_window_kind_to_the_domain_and_binds_picks_to_it() {
        let kind = TableWindowKit::selectable_window_kind("rows");
        assert_eq!(kind.id, TableWindowKit::KIND_ID);
        assert!(kind.actions.is_empty(), "a selectable table dispatches the app-level framework interaction verbs, not a window-private action");
        assert_eq!(kind.interactions.iter().map(|interaction| interaction.as_str()).collect::<Vec<_>>(), vec!["rows"]);
        assert!(TableWindowKit::window_kind().interactions.is_empty());
        let view = TableView { columns: vec!["a".into()], rows: vec![vec!["1".into()], vec!["2".into()]] };
        let ids = vec!["kind-a".to_string(), "kind-b".to_string()];
        let node = TableWindowKit::render_selectable(&view, &ids, &["kind-b".to_string()], "rows", "object", Locale::En).expect("selectable table");
        let Component::Surface(props) = &node.component else { panic!("expected Surface") };
        let mut scene: semio_ui_scene::TableScene = semio_ui_scene::decode(props).expect("table scene");
        for carrier in &node.children {
            assert!(semio_ui_scene::SceneDoc::merge_lane(&mut scene, carrier.key.as_str(), semio_plugin_testing_instance_laws::built_carrier_text(carrier)));
        }
        assert_eq!((scene.domain_id.as_deref(), scene.domain_granularity_id.as_deref()), (Some("rows"), Some("object")));
        assert_eq!(scene.rows_json, r#"[{"0":"1","id":"kind-a"},{"0":"2","id":"kind-b"}]"#);
        let selection: serde_json::Value = serde_json::from_str(scene.selection_json.as_deref().expect("selection")).expect("selection json");
        assert_eq!(selection["selectedIds"], serde_json::json!(["kind-b"]));
    }

    #[semio_framework_async_macros::async_test]
    async fn table_kit_editable_cells_preserve_stable_address_and_revision_arguments() {
        let mut args = UiMapBuilder::try_new().expect("argument map");
        args.try_insert("sheetName".into(), UiValue::Text(UiText::try_from_str("Sheet 1").unwrap())).unwrap();
        args.try_insert("row".into(), UiValue::Number(41.0)).unwrap();
        args.try_insert("column".into(), UiValue::Number(7.0)).unwrap();
        args.try_insert("revision".into(), UiValue::Text(UiText::try_from_str("0123456789abcdef").unwrap())).unwrap();
        let view = TableView { columns: vec!["Sheet".into(), "Value".into()], rows: vec![vec!["Sheet 1".into(), "before".into()]] };
        let node = TableWindowKit::render_editable_cells(&view, "s.stdio.xlsx@ecma-376/*#editor", &[EditableTableCell::new(0, 1, "set-cell", UiValue::Map(args.finish()))], Locale::En).expect("editable table scene");
        let Component::Surface(props) = &node.component else { panic!("expected Surface") };
        let mut scene: semio_ui_scene::TableScene = semio_ui_scene::decode(props).expect("table scene");
        for carrier in &node.children {
            assert!(semio_ui_scene::SceneDoc::merge_lane(&mut scene, carrier.key.as_str(), semio_plugin_testing_instance_laws::built_carrier_text(carrier)));
        }
        let rows: serde_json::Value = serde_json::from_str(&scene.rows_json).expect("rows json");
        assert_eq!(rows[0]["1"]["kind"], "editableText");
        assert_eq!(rows[0]["1"]["action"]["args"]["sheetName"], "Sheet 1");
        assert_eq!(rows[0]["1"]["action"]["args"]["row"].as_f64(), Some(41.0), "a UiValue number travels as its f64");
        assert_eq!(rows[0]["1"]["action"]["args"]["column"].as_f64(), Some(7.0), "a UiValue number travels as its f64");
        assert_eq!(rows[0]["1"]["action"]["args"]["revision"], "0123456789abcdef");
    }

    #[semio_framework_async_macros::async_test]
    async fn table_kit_pages_large_tables_without_losing_rows() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../🔨️modules/🖱️ui/🎬️scene/🧪️tests/🧫️fixtures/🚚️table-lanes/🔣️.json")).unwrap();
        let count = fixture["rowCount"].as_u64().unwrap() as usize;
        let value = fixture["row"]["0"].as_str().unwrap();
        let view = TableView { columns: vec!["Name".into()], rows: (0..count).map(|_| vec![value.into()]).collect() };
        let node = TableWindowKit::render(&view, Locale::En).expect("large table assembles");
        let rows = node.children.iter().find(|child| child.key.as_str() == semio_ui_scene::TABLE_ROWS_LANE_KEY).expect("paged row carrier");
        let decoded: serde_json::Value = serde_json::from_str(&semio_plugin_testing_instance_laws::built_carrier_text(rows)).unwrap();
        assert_eq!(decoded.as_array().unwrap().len(), count);
        assert_eq!(decoded[count - 1]["0"], value);
        assert!(rows.children.len() > 1);
    }

    fn table_fixture_row(index: &usize) -> UiAssemblyResult<BuiltNode> {
        let key = format!("space:{index}");
        let name = format!("Studio {index}");
        table_window_row(&key, &[name.as_str(), "atelier"], [row_action(IconName::FolderOpen.as_str(), "Open", "openSpace", RowActionPlacement::Row)?], Some(row_target("s.space.home", None, Some("openSpace"))?))
    }

    fn table_fixture(windows: &TreeWindows<'_>, total: usize) -> BuiltNode {
        let entries: Vec<usize> = (0..total).collect();
        TableWindowKit::render_rows(windows, "Studios", &["Name", "Kind"], Some("Actions"), &entries, table_fixture_row).expect("windowed table")
    }

    #[semio_framework_async_macros::async_test]
    async fn table_kit_render_rows_builds_one_table_node_with_one_record_per_row() {
        let node = table_fixture(&TreeWindows::unhosted(), 3);
        let Component::Table(props) = &node.component else { panic!("expected Table") };
        assert_eq!(node.key.as_str(), TableWindowKit::KIND_ID);
        assert_eq!(props.label.0.as_str(), "Studios");
        assert_eq!(props.columns.iter().map(|column| column.0.as_str()).collect::<Vec<_>>(), ["Name", "Kind"]);
        assert_eq!(props.actions_label.as_ref().map(|label| label.0.as_str()), Some("Actions"));
        assert_eq!(props.window.map(|window| (window.total, window.offset)), Some((3, 0)));
        assert_eq!(node.children.len(), 3);
        let row = node.children.get(1).expect("second row");
        assert_eq!(row.key.as_str(), "space:1");
        let Component::TableRow(row_props) = &row.component else { panic!("expected TableRow") };
        assert_eq!(row_props.cells.iter().map(|cell| cell.as_str()).collect::<Vec<_>>(), ["Studio 1", "atelier"]);
        assert!(row.children.is_empty(), "cells and row actions are props, never child records");
    }

    #[semio_framework_async_macros::async_test]
    async fn table_kit_render_rows_carries_row_actions_and_the_row_activation_as_props() {
        let node = table_fixture(&TreeWindows::unhosted(), 1);
        let row = node.children.get(0).expect("row");
        let Component::TableRow(props) = &row.component else { panic!("expected TableRow") };
        let action = props.row_actions.get(0).expect("row action");
        assert_eq!(action.verb.as_str(), "openSpace");
        assert_eq!(action.label.as_ref().map(|label| label.0.as_str()), Some("Open"));
        let target = props.target.as_ref().expect("the row's one target");
        assert_eq!((target.scope.as_str(), target.activation.as_ref().map(|verb| verb.as_str())), ("s.space.home", Some("openSpace")));
        assert!(row.bindings.iter().all(|binding| binding.trigger != Trigger::Activate), "a row's activation is its target verb, never a record binding");
    }

    #[semio_framework_async_macros::async_test]
    async fn table_kit_render_rows_serves_exactly_the_hosts_window_on_the_shared_ledger() {
        let view = ViewModel {
            tree_windows: vec![TreeWindowRequest { body_key: "body".to_string(), node_key: TableWindowKit::KIND_ID.to_string(), open: Some(true), offset: 200, rows: 20 }],
            ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)
        };
        let windows = TreeWindows::for_body(&view, "body");
        let node = table_fixture(&windows, 500);
        let Component::Table(props) = &node.component else { panic!("expected Table") };
        assert_eq!(props.window.map(|window| (window.total, window.offset)), Some((500, 200)));
        assert_eq!(node.children.len(), 20);
        assert_eq!(node.children.get(0).expect("first served row").key.as_str(), "space:200");
        assert_eq!(windows.nodes_remaining(), TREE_WINDOW_BODY_NODE_BUDGET - 21, "the table and its rows are charged to the body ledger the tree panels spend");
    }

    #[semio_framework_async_macros::async_test]
    async fn table_kit_windowed_editable_rows_materialize_only_the_requested_slice() {
        let view = ViewModel {
            tree_windows: vec![TreeWindowRequest { body_key: "body".to_string(), node_key: TableWindowKit::KIND_ID.to_string(), open: Some(true), offset: 200, rows: 3 }],
            locale: Locale::En,
            ..ViewModel::new(Locale::En, semio_ui_locale::Terminology::Native)
        };
        let windows = TreeWindows::for_body(&view, "body");
        let node = TableWindowKit::render_indexed_rows(&windows, "Values", &["Value"], None, 500, |row| {
            let mut args = UiMapBuilder::try_new().expect("arguments");
            args.try_insert("row".into(), UiValue::Number(row as f64)).expect("row");
            args.try_insert("column".into(), UiValue::Number(0.0)).expect("column");
            args.try_insert("revision".into(), UiValue::Text(UiText::try_from_str("0123456789abcdef").unwrap())).expect("revision");
            let mut remove_args = UiMapBuilder::try_new().expect("remove arguments");
            remove_args.try_insert("row".into(), UiValue::Number(row as f64)).expect("row");
            remove_args.try_insert("revision".into(), UiValue::Text(UiText::try_from_str("0123456789abcdef").unwrap())).expect("revision");
            let remove = row_action("trash-2", "Remove row", "remove-row", RowActionPlacement::Row)?;
            let target = row_target("s.stdio.csv@rfc4180/*#editor", Some(UiValue::Map(remove_args.finish())), None)?;
            editable_table_window_row(
                &format!("row-{row}"),
                "s.stdio.csv@rfc4180/*#editor",
                Locale::En,
                [WindowedEditableTableCell::new(format!("value-{row}"), "Value", "set-cell", UiValue::Map(args.finish())).publication_revision(semio_ui_contract::UiPublicationRevision(11))],
                [remove],
                Some(target),
            )
        })
        .expect("windowed editable table");
        let Component::Table(props) = &node.component else { panic!("expected table") };
        assert_eq!(props.window.map(|window| (window.total, window.offset)), Some((500, 200)));
        assert_eq!(node.children.len(), 3);
        assert_eq!(node.children[0].key.as_str(), "row-200");
        let input = &node.children[0].children[0];
        let Component::Input(input_props) = &input.component else { panic!("editable row cell is an input") };
        assert_eq!(input_props.value.as_str(), "value-200");
        let binding = input.bindings.iter().find(|binding| binding.trigger == Trigger::Commit).expect("commit binding");
        let Some(UiValue::Map(arguments)) = &binding.args else { panic!("static cell address is a map") };
        assert!(matches!(arguments.iter().find_map(|(key,value)|(key.as_str()=="row").then_some(value)), Some(UiValue::Number(value)) if value == 200.0));
        let Component::TableRow(row_props) = &node.children[0].component else { panic!("editable row is a TableRow") };
        let mut row_actions = row_props.row_actions.iter();
        let (Some(action), None) = (row_actions.next(), row_actions.next()) else { panic!("the row carries exactly its remove action, as a prop") };
        assert_eq!(action.label.as_ref().map(|label| label.0.as_str()), Some("Remove row"));
        let binding = row_props.target.as_ref().expect("the row's one target").binding(&action.verb).expect("credited remove binding");
        assert_eq!(binding.trigger, Trigger::Activate);
        assert_eq!(binding.action.name.as_str(), "remove-row");
        let Some(UiValue::Map(arguments)) = &binding.args else { panic!("remove address is a map") };
        assert!(matches!(arguments.iter().find_map(|(key,value)|(key.as_str()=="row").then_some(value)), Some(UiValue::Number(value)) if value == 200.0));
        assert!(matches!(arguments.iter().find_map(|(key,value)|(key.as_str()=="revision").then_some(value)), Some(UiValue::Text(value)) if value.as_str() == "0123456789abcdef"));
    }

    #[semio_framework_async_macros::async_test]
    async fn frozen_row_inputs_keep_absolute_child_and_draft_authority() {
        use semio_plugin_window_kits_rich::table_kit::{FrozenAxis, editable_table_window_row_picking_indexed};
        let axis = FrozenAxis::new(100, 1, 30, 2);
        let cells = axis.indices().map(|column| {
            let mut args = UiMapBuilder::try_new().expect("arguments");
            args.try_insert("column".into(), UiValue::Number(column as f64)).expect("column");
            WindowedEditableTableCell::new(format!("value-{column}"), "Cell", "set-cell", UiValue::Map(args.finish())).publication_revision(semio_ui_contract::UiPublicationRevision(11))
        });
        let ids = ["sheet!A1".to_owned(), "sheet!AE1".to_owned(), "sheet!AF1".to_owned()];
        let row = editable_table_window_row_picking_indexed("row-1", "fixture.editor", Locale::En, &axis, cells, Vec::new(), None, &ids).expect("frozen row");
        let row = TableWindowKit::with_row_header(row, "3").expect("authored header");
        assert_eq!(row.children.iter().map(|child| child.key.as_str()).collect::<Vec<_>>(), ["cell-0", "cell-30", "cell-31"]);
        let Component::TableRow(props) = &row.component else { panic!("row") };
        assert_eq!(props.header.as_ref().map(|header| header.0.as_str()), Some("3"));
        assert_eq!(props.cell_ids.iter().map(|id| id.as_str()).collect::<Vec<_>>(), ids.iter().map(String::as_str).collect::<Vec<_>>());
        for (child, column) in row.children.iter().zip([0usize, 30, 31]) {
            let Component::Input(input) = &child.component else { panic!("input") };
            assert!(input.draft_target.as_ref().unwrap().as_str().ends_with(&format!("/{column}")));
            let binding = child.bindings.iter().find(|binding| binding.trigger == Trigger::Commit).unwrap();
            let Some(UiValue::Map(arguments)) = &binding.args else { panic!("arguments") };
            assert!(matches!(arguments.iter().find_map(|(key,value)| (key.as_str() == "column").then_some(value)), Some(UiValue::Number(value)) if *value == column as f64));
        }
        let too_few = [WindowedEditableTableCell::read_only("one", "one")];
        assert!(editable_table_window_row_picking_indexed("row-1", "fixture.editor", Locale::En, &axis, too_few, Vec::new(), None, &ids).is_err());
    }

    #[semio_framework_async_macros::async_test]
    async fn ordinary_row_refuses_misaligned_cell_pick_ids() {
        use semio_plugin_window_kits_rich::table_kit::editable_table_window_row_picking;
        let cells = [WindowedEditableTableCell::read_only("one", "one")];
        let ids = ["sheet!A1".to_owned(), "sheet!B1".to_owned()];
        assert!(editable_table_window_row_picking("row-1", "fixture.editor", Locale::En, 0, cells, Vec::new(), None, &ids).is_err());
    }

    #[semio_framework_async_macros::async_test]
    async fn table_cell_draft_target_tracks_semantic_address_without_revision() {
        fn target(controller_id: &str, row_key: &str, column: usize, action_id: &str, revision: &str) -> UiText {
            let mut args = UiMapBuilder::try_new().expect("arguments");
            args.try_insert("revision".into(), UiValue::Text(UiText::try_from_str(revision).expect("revision"))).expect("revision argument");
            let row = editable_table_window_row_at(
                row_key,
                controller_id,
                Locale::En,
                column,
                [WindowedEditableTableCell::new("draft", "Value", action_id, UiValue::Map(args.finish())).publication_revision(semio_ui_contract::UiPublicationRevision(11))],
                Vec::new(),
                None,
            )
            .expect("editable row");
            let Component::Input(props) = &row.children[0].component else { panic!("editable input") };
            props.draft_target.clone().expect("semantic draft target")
        }

        let first = target("s.stdio.csv@rfc4180/*#editor", "row-7", 3, "set-cell", "revision-a");
        assert_eq!(first, target("s.stdio.csv@rfc4180/*#editor", "row-7", 3, "set-cell", "revision-b"));
        assert_ne!(first, target("s.stdio.csv@rfc4180/*#editor", "row-8", 3, "set-cell", "revision-a"));
        assert_ne!(first, target("s.stdio.csv@rfc4180/*#editor", "row-7", 4, "set-cell", "revision-a"));
        assert_ne!(first, target("s.stdio.csv@rfc4180/*#editor", "row-7", 3, "replace-cell", "revision-a"));
        assert_ne!(first, target("s.stdio.tsv@ietf/*#editor", "row-7", 3, "set-cell", "revision-a"));
    }

    #[semio_framework_async_macros::async_test]
    async fn table_cell_presentation_paints_idle_text_while_editing_keeps_the_canonical_value() {
        let mut args = UiMapBuilder::try_new().expect("arguments");
        args.try_insert("revision".into(), UiValue::Text(UiText::try_from_str("revision-a").expect("revision"))).expect("revision argument");
        let row = editable_table_window_row_at(
            "row-1",
            "s.stdio.xlsx@ecma-376/*#editor",
            Locale::En,
            0,
            [
                WindowedEditableTableCell::new("0.5", "Value", "set-cell", UiValue::Map(args.finish())).publication_revision(semio_ui_contract::UiPublicationRevision(11)).presentation("50%"),
                WindowedEditableTableCell::read_only("0.25", "Read only").presentation("25%"),
            ],
            Vec::new(),
            None,
        )
        .expect("editable row");
        let Component::Input(props) = &row.children[0].component else { panic!("editable input") };
        assert_eq!(props.value.as_str(), "0.5");
        assert_eq!(props.presentation.as_ref().map(UiText::as_str), Some("50%"));
        let Component::TableRow(row_props) = &row.component else { panic!("editable row is a TableRow") };
        assert_eq!(row_props.cells.iter().map(UiText::as_str).collect::<Vec<_>>(), ["50%", "25%"]);
    }

    #[semio_framework_async_macros::async_test]
    async fn a_deep_window_asking_for_the_whole_ledger_leaves_its_unrequested_ancestors_a_row() {
        let separator = semio_ui_contract::TREE_WINDOW_PATH_SEPARATOR;
        for rows in [1, 88, 89, 90, 128, 4096] {
            let view = ViewModel {
                tree_windows: vec![TreeWindowRequest { body_key: "body".into(), node_key: format!("outer{separator}inner{separator}grid"), open: Some(true), offset: 0, rows }],
                ..ViewModel::new(Locale::En, Terminology::Native)
            };
            let windows = TreeWindows::for_body(&view, "body");
            assert!(windows.slice("outer", true, 5).len >= 1, "{rows} requested rows left the outer container empty");
        }
    }

    #[semio_framework_async_macros::async_test]
    async fn table_projections_apply_only_to_the_addressed_window_and_body() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🪟️window-kits/📊️table/🧪️tests/🧫️fixtures/↔️two-axis/🔣️.json")).unwrap();
        let scoped = &fixture["columnProjection"];
        let column_path = table_column_window_key(TableWindowKit::KIND_ID);
        let window = scoped["window"].as_str().unwrap();
        let scoped_key = semio_ui_contract::WindowTableProjection { window, path: &column_path }.key();
        let scoped_row_key = semio_ui_contract::WindowTableProjection { window, path: TableWindowKit::KIND_ID }.key();
        for case in scoped["cases"].as_array().unwrap() {
            let view = ViewModel {
                window_id: case["window"].as_str().map(str::to_owned),
                tree_windows: vec![
                    TreeWindowRequest { body_key: "body".into(), node_key: column_path.clone(), open: Some(true), offset: fixture["columnOffset"].as_u64().unwrap() as u32, rows: fixture["columnCount"].as_u64().unwrap() as u32 },
                    TreeWindowRequest { body_key: "body".into(), node_key: scoped_key.clone(), open: Some(true), offset: scoped["offset"].as_u64().unwrap() as u32, rows: scoped["rows"].as_u64().unwrap() as u32 },
                    TreeWindowRequest { body_key: "body".into(), node_key: TableWindowKit::KIND_ID.into(), open: Some(true), offset: fixture["rowOffset"].as_u64().unwrap() as u32, rows: fixture["rowCount"].as_u64().unwrap() as u32 },
                    TreeWindowRequest { body_key: "body".into(), node_key: scoped_row_key.clone(), open: Some(true), offset: scoped["rowOffset"].as_u64().unwrap() as u32, rows: scoped["rowCount"].as_u64().unwrap() as u32 },
                ],
                ..ViewModel::new(Locale::En, Terminology::Native)
            };
            let windows = TreeWindows::for_body(&view, case["body"].as_str().unwrap());
            let total = fixture["columnTotal"].as_u64().unwrap() as usize;
            let table = TableWindowKit::render_indexed_matrix_with_id(
                &windows, TableWindowKit::KIND_ID, "Matrix", "Row", "Column", total,
                |column| Label::try_from(column.to_string()).map_err(|_| ui_assembly_error("fixture.column")),
                None, fixture["rowTotal"].as_u64().unwrap() as usize,
                |row, columns| table_window_row(&format!("row-{row}"), &vec!["cell"; columns.len()], [], None),
            ).expect("column projection");
            let Component::Table(props) = &table.component else { panic!("table") };
            let offset = props.column_window.as_ref().unwrap().offset as u64;
            let count = props.columns.len() as u64;
            assert_eq!(offset, case["expected"][0].as_u64().unwrap());
            assert_eq!(count, case["expected"][1].as_u64().unwrap());
            assert_eq!(u64::from(props.window.as_ref().unwrap().offset), case["expectedRowOffset"].as_u64().unwrap());
        }
    }

    #[semio_framework_async_macros::async_test]
    async fn frozen_table_initial_position_yields_to_host_requests() {
        for requested in [false, true] {
            let requests = if requested { vec![
                TreeWindowRequest { body_key: "body".into(), node_key: "grid".into(), open: Some(true), offset: 20, rows: 3 },
                TreeWindowRequest { body_key: "body".into(), node_key: table_column_window_key("grid"), open: Some(true), offset: 30, rows: 3 },
            ] } else { vec![] };
            let view = ViewModel { tree_windows: requests, ..ViewModel::new(Locale::En, Terminology::Native) };
            let windows = TreeWindows::for_body(&view, "body");
            let table = TableWindowKit::render_frozen_matrix_picking_prepared_initial_with_id(
                &windows, "grid", "Matrix", "Row", "Column", 100,
                |column| Label::try_from(column.to_string()).map_err(|_| ui_assembly_error("fixture.column")),
                None, 100, 1, 1, (6, 3), |_, _| Ok(()),
                |row, columns, _| {
                    let values: Vec<_> = columns.indices().map(|column| format!("r{row}c{column}")).collect();
                    table_window_row(&format!("row-{row}"), &values.iter().map(String::as_str).collect::<Vec<_>>(), [], None)
                }, None,
            ).expect("frozen table");
            let Component::Table(props) = &table.component else { panic!("table") };
            let (row, column) = if requested { (20, 30) } else { (6, 3) };
            assert_eq!(props.window.unwrap().offset, row);
            assert_eq!(props.column_window.unwrap().offset, column);
            assert_eq!(props.columns[0].0.as_str(), "0");
            assert_eq!(props.columns[1].0.as_str(), column.to_string());
            assert_eq!(table.children[0].key.as_str(), "row-0");
            assert_eq!(table.children[1].key.as_str(), format!("row-{row}"));
        }
    }

    #[semio_framework_async_macros::async_test]
    async fn frozen_table_admits_a_small_or_closed_requested_window() {
        for open in [true, false] {
            let view = ViewModel {
                tree_windows: vec![
                    TreeWindowRequest { body_key: "body".into(), node_key: "grid".into(), open: Some(open), offset: 20, rows: 1 },
                    TreeWindowRequest { body_key: "body".into(), node_key: table_column_window_key("grid"), open: Some(open), offset: 30, rows: 1 },
                ],
                ..ViewModel::new(Locale::En, Terminology::Native)
            };
            let windows = TreeWindows::for_body(&view, "body");
            let table = TableWindowKit::render_frozen_matrix_picking_prepared_with_id(
                &windows, "grid", "Matrix", "Row", "Column", 100,
                |column| Label::try_from(column.to_string()).map_err(|_| ui_assembly_error("fixture.column")),
                None, 100, 2, 2, |_, _| Ok(()),
                |row, columns, _| {
                    let values: Vec<_> = columns.indices().map(|column| format!("r{row}c{column}")).collect();
                    table_window_row(&format!("row-{row}"), &values.iter().map(String::as_str).collect::<Vec<_>>(), [], None)
                }, None,
            ).expect("frozen table");
            let Component::Table(props) = &table.component else { panic!("table") };
            if open {
                assert_eq!((props.frozen_rows, props.frozen_columns), (Some(2), Some(2)));
                assert_eq!(props.columns.iter().map(|label| label.0.as_str()).collect::<Vec<_>>(), ["0", "1", "30"]);
                assert_eq!(table.children.iter().map(|row| row.key.as_str()).collect::<Vec<_>>(), ["row-0", "row-1", "row-20"]);
            } else {
                assert_eq!((props.frozen_rows, props.frozen_columns), (Some(0), Some(0)));
                assert!(table.children.is_empty());
            }
        }
    }

    #[semio_framework_async_macros::async_test]
    async fn frozen_table_admits_both_bands_with_logical_indices() {
        let view = ViewModel {
            tree_windows: vec![
                TreeWindowRequest { body_key: "body".into(), node_key: "grid".into(), open: Some(true), offset: 20, rows: 3 },
                TreeWindowRequest { body_key: "body".into(), node_key: table_column_window_key("grid"), open: Some(true), offset: 30, rows: 3 },
            ],
            ..ViewModel::new(Locale::En, Terminology::Native)
        };
        let windows = TreeWindows::for_body(&view, "body");
        let table = TableWindowKit::render_frozen_matrix_picking_prepared_with_id(
            &windows, "grid", "Matrix", "Row", "Column", 100,
            |column| Label::try_from(column.to_string()).map_err(|_| ui_assembly_error("fixture.column")),
            None, 100, 1, 1, |_, _| Ok(()),
            |row, columns, _| {
                let values: Vec<_> = columns.indices().map(|column| format!("r{row}c{column}")).collect();
                let cells: Vec<_> = values.iter().map(String::as_str).collect();
                table_window_row(&format!("row-{row}"), &cells, [], None)
            }, None,
        ).expect("frozen table");
        let Component::Table(props) = &table.component else { panic!("table") };
        assert_eq!((props.frozen_rows, props.frozen_columns), (Some(1), Some(1)));
        assert_eq!((props.window.unwrap().offset, props.column_window.unwrap().offset), (20, 30));
        assert_eq!(props.columns.iter().map(|label| label.0.as_str()).collect::<Vec<_>>(), ["0", "30", "31"]);
        assert_eq!(table.children.iter().map(|row| row.key.as_str()).collect::<Vec<_>>(), ["row-0", "row-20", "row-21"]);
        let Component::TableRow(row) = &table.children[1].component else { panic!("row") };
        assert_eq!(row.cells.iter().map(|cell| cell.as_str()).collect::<Vec<_>>(), ["r20c0", "r20c30", "r20c31"]);
    }

    #[semio_framework_async_macros::async_test]
    async fn table_kit_projects_independent_row_and_column_windows_with_logical_addresses() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🪟️window-kits/📊️table/🧪️tests/🧫️fixtures/↔️two-axis/🔣️.json")).expect("two-axis fixture");
        let row_total = fixture["rowTotal"].as_u64().unwrap() as usize;
        let column_total = fixture["columnTotal"].as_u64().unwrap() as usize;
        let row_offset = fixture["rowOffset"].as_u64().unwrap() as u32;
        let row_count = fixture["rowCount"].as_u64().unwrap() as u32;
        let column_offset = fixture["columnOffset"].as_u64().unwrap() as u32;
        let column_count = fixture["columnCount"].as_u64().unwrap() as u32;
        let view = ViewModel {
            tree_windows: vec![
                TreeWindowRequest { body_key: "body".into(), node_key: TableWindowKit::KIND_ID.into(), open: Some(true), offset: row_offset, rows: row_count },
                TreeWindowRequest { body_key: "body".into(), node_key: table_column_window_key(TableWindowKit::KIND_ID), open: Some(true), offset: column_offset, rows: column_count },
            ],
            locale: Locale::En,
            ..ViewModel::new(Locale::En, semio_ui_locale::Terminology::Native)
        };
        let windows = TreeWindows::for_body(&view, "body");
        let node = TableWindowKit::render_indexed_matrix_with_id(
            &windows,
            TableWindowKit::KIND_ID,
            "Matrix",
            "Row",
            "Column",
            column_total,
            |column| Label::try_from(format!("Column {}", column + 1)).map_err(|_| ui_assembly_error("fixture.column")),
            None,
            row_total,
            |row, columns| {
                let offset = columns.start;
                let cells = columns
                    .map(|column| {
                        let mut args = UiMapBuilder::try_new().expect("arguments");
                        args.try_insert("row".into(), UiValue::Number(row as f64)).expect("row");
                        args.try_insert("column".into(), UiValue::Number(column as f64)).expect("column");
                        Ok(WindowedEditableTableCell::new(format!("r{row}c{column}"), format!("Column {}", column + 1), "set-cell", UiValue::Map(args.finish())).publication_revision(semio_ui_contract::UiPublicationRevision(11)))
                    })
                    .collect::<UiAssemblyResult<Vec<_>>>()?;
                editable_table_window_row_at(&format!("row-{row}"), "s.stdio.csv@rfc4180/*#editor", Locale::En, offset, cells, Vec::new(), None)
            },
        )
        .expect("two-axis table");
        let Component::Table(props) = &node.component else { panic!("table") };
        assert_eq!(props.window.map(|window| (window.total, window.offset)), Some((row_total as u32, row_offset)));
        assert_eq!(props.column_window.map(|window| (window.total, window.offset)), Some((column_total as u32, column_offset)));
        assert_eq!(props.row_label.as_ref().map(|label| label.0.as_str()), Some("Row"));
        assert_eq!(props.column_label.as_ref().map(|label| label.0.as_str()), Some("Column"));
        assert_eq!(props.columns.iter().map(|label| label.0.as_str()).collect::<Vec<_>>(), ["Column 701", "Column 702", "Column 703"]);
        assert_eq!(node.children.iter().map(|row| row.key.as_str()).collect::<Vec<_>>(), ["row-400", "row-401"]);
        let row = &node.children[0];
        assert_eq!(row.children.iter().map(|cell| cell.key.as_str()).collect::<Vec<_>>(), ["cell-700", "cell-701", "cell-702"]);
        let Component::Input(input) = &row.children[2].component else { panic!("input") };
        assert_eq!(input.value.as_str(), "r400c702");
        let binding = row.children[2].bindings.iter().find(|binding| binding.trigger == Trigger::Commit).expect("commit");
        let Some(UiValue::Map(args)) = &binding.args else { panic!("args") };
        assert!(matches!(args.iter().find_map(|(key, value)| (key.as_str() == "row").then_some(value)), Some(UiValue::Number(value)) if value == 400.0));
        assert!(matches!(args.iter().find_map(|(key, value)| (key.as_str() == "column").then_some(value)), Some(UiValue::Number(value)) if value == 702.0));
        assert_eq!(fixture["cells"][0][2], "r400c702");
    }

    #[semio_framework_async_macros::async_test]
    async fn table_kit_first_paint_stays_inside_the_body_node_budget_at_any_row_count() {
        let windows = TreeWindows::unhosted();
        let node = table_fixture(&windows, 10_000);
        let Component::Table(props) = &node.component else { panic!("expected Table") };
        assert_eq!(props.window.map(|window| window.total), Some(10_000));
        assert!(node.children.len() + 1 <= TREE_WINDOW_BODY_NODE_BUDGET, "a first paint of 10 000 rows builds {} records", node.children.len() + 1);
        assert_eq!(node.children.len(), TREE_WINDOW_DEFAULT_ROWS as usize, "an unhosted first paint serves one default viewport of rows");
    }

    /// 📊️ A Home-shaped row: six cells, five row actions and a row activation, all verbs on ONE target carrying the
    /// `spaceId` argument map.
    fn heavy_table_row(index: &usize) -> UiAssemblyResult<BuiltNode> {
        let key = format!("space:{index}");
        let mut args = UiMapBuilder::try_new().ok_or_else(|| ui_assembly_error("fixture.args"))?;
        args.push("spaceId".to_owned(), UiValue::Text(UiText::try_from_str(&key).ok_or_else(|| ui_assembly_error("fixture.arg"))?)).map_err(|_| ui_assembly_error("fixture.arg"))?;
        let name = format!("Studio {index}");
        let actions = [("folder-open", "openSpace"), ("pencil", "renameSpace"), ("link", "shareSpace"), ("trash-2", "deleteSpace"), ("users", "manageSpace")]
            .into_iter()
            .map(|(icon, verb)| row_action(icon, verb, verb, RowActionPlacement::Row))
            .collect::<UiAssemblyResult<Vec<_>>>()?;
        table_window_row(&key, &[name.as_str(), "Atelier", "Private", "1", "2026-09-25 23:05", "Hub"], actions, Some(row_target("s.space.home", Some(UiValue::Map(args.finish())), Some("openSpace"))?))
    }

    #[doc(hidden)]
pub fn requested(rows: u32) -> ViewModel {
        ViewModel {
            tree_windows: vec![TreeWindowRequest { body_key: "body".to_string(), node_key: TableWindowKit::KIND_ID.to_string(), open: Some(true), offset: 0, rows }],
            ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)
        }
    }

    #[semio_framework_async_macros::async_test]
    async fn table_kit_ends_a_window_of_heavy_rows_inside_the_body_item_budget() {
        let view = requested(100);
        let windows = TreeWindows::for_body(&view, "body");
        let entries: Vec<usize> = (0..500).collect();
        let node = TableWindowKit::render_rows(&windows, "Studios", &["Name", "Kind", "Visibility", "Members", "Updated", "Origin"], Some("Actions"), &entries, heavy_table_row).expect("windowed table");
        let Component::Table(props) = &node.component else { panic!("expected Table") };
        let rows = node.children.len();
        assert_eq!(props.window.map(|window| (window.total, window.offset)), Some((500, 0)), "a shortened window still spans the whole logical table");
        assert!(rows > 0 && rows < 100, "heavy rows end the window early: {rows} of 100 requested");
        let priced = semio_ui_runtime::surface_subtree_items(&node).expect("bounded census");
        assert!(priced <= TREE_WINDOW_BODY_ITEM_BUDGET + TREE_WINDOW_FIXED_NODE_ITEMS, "{rows} rows priced {priced} items against a body budget of {TREE_WINDOW_BODY_ITEM_BUDGET}");
        assert_eq!(windows.nodes_remaining(), TREE_WINDOW_BODY_NODE_BUDGET - 1 - rows, "the records of the rows that were not built go back to the ledger");
        assert!(windows.items_remaining() < semio_ui_runtime::surface_subtree_items(&heavy_table_row(&0).expect("heavy row")).expect("bounded census"), "the window ends only when the next row no longer fits");
    }

    #[semio_framework_async_macros::async_test]
    async fn table_kit_serves_a_whole_window_of_light_rows() {
        let view = requested(60);
        let windows = TreeWindows::for_body(&view, "body");
        let node = table_fixture(&windows, 500);
        assert_eq!(node.children.len(), 60, "rows well inside the item budget are all materialised");
        assert!(windows.items_remaining() > 0);
    }

    /// 🏠️ Row actions travel ONLY as `RowAction` verbs on the row's ONE `RowTarget` — the one representation every
    /// renderer paints in the table's trailing actions column — never as `row-action-<i>` child records nor as one argument
    /// map per action. A Home-shaped row (six cells, five labelled row actions and a row activation) costs at most the
    /// fixture's `maxRowItems` reconcile items (68, down from ~120 when every action carried its own map), so the body
    /// budget serves the whole default window (48 rows; 27 before, ticket 26/09/23 session 14 U6 T4) and the window stamp
    /// still carries the full extent the host pages. Fixture and schema `🪟️window-kits/📊️table/🧫️fixtures/🏠️row-capacity`;
    /// oracle: the rows read back are compared with the fixture as serde_json values.
    #[semio_framework_async_macros::async_test]
    async fn home_shaped_rows_carry_actions_as_props_and_fill_the_default_window() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🪟️window-kits/📊️table/🧪️tests/🧫️fixtures/🏠️row-capacity/🔣️.json")).expect("row-capacity fixture");
        let text = |value: &serde_json::Value| value.as_str().expect("fixture text").to_owned();
        let controller = text(&fixture["controller"]);
        let row = &fixture["row"];
        let cells = row["cells"].as_array().expect("cells").iter().map(text).collect::<Vec<_>>();
        let actions = row["actions"].as_array().expect("actions");
        let argument = text(&row["argument"]);
        let id_length = row["idLength"].as_u64().expect("id length") as usize;
        let columns = fixture["columns"].as_array().expect("columns").iter().map(text).collect::<Vec<_>>();
        let build = |index: &usize| -> UiAssemblyResult<BuiltNode> {
            let id = format!("{index:0id_length$}");
            let mut args = UiMapBuilder::try_new().ok_or_else(|| ui_assembly_error("fixture.args"))?;
            args.push(argument.clone(), UiValue::Text(UiText::try_from_str(&id).ok_or_else(|| ui_assembly_error("fixture.arg"))?)).map_err(|_| ui_assembly_error("fixture.arg"))?;
            let row_actions =
                actions.iter().map(|action| row_action(action["icon"].as_str().expect("icon"), action["label"].as_str().expect("label"), action["verb"].as_str().expect("verb"), RowActionPlacement::Row)).collect::<UiAssemblyResult<Vec<_>>>()?;
            let target = row_target(&controller, Some(UiValue::Map(args.finish())), row["activation"].as_str())?;
            table_window_row(&format!("{}{id}", text(&row["keyPrefix"])), &cells.iter().map(String::as_str).collect::<Vec<_>>(), row_actions, Some(target))
        };
        let rows = fixture["window"]["rows"].as_u64().expect("window rows") as u32;
        assert_eq!(rows, TREE_WINDOW_DEFAULT_ROWS, "the fixture pins the host's default window");
        let view = requested(rows);
        let windows = TreeWindows::for_body(&view, "body");
        let entries: Vec<usize> = (0..fixture["window"]["total"].as_u64().expect("total") as usize).collect();
        let node = TableWindowKit::render_rows(&windows, &text(&fixture["tableLabel"]), &columns.iter().map(String::as_str).collect::<Vec<_>>(), Some(text(&fixture["actionsLabel"]).as_str()), &entries, &build).expect("windowed table");
        let row_cost = semio_ui_runtime::surface_subtree_items(node.children.iter().next().expect("a served Home row")).expect("row census");
        assert!(row_cost as u64 <= fixture["expect"]["maxRowItems"].as_u64().expect("max row items"), "a Home-shaped row costs {row_cost} reconcile items");
        let admitted = (TREE_WINDOW_BODY_ITEM_BUDGET / row_cost).min(rows as usize);
        assert_eq!(node.children.len(), admitted, "the window serves every Home-shaped row the body's reconcile budget admits");
        assert!(node.children.len() as u64 >= fixture["expect"]["minRowsPerWindow"].as_u64().expect("min rows per window"), "one default window serves {} Home rows", node.children.len());
        let Component::Table(table) = &node.component else { panic!("expected Table") };
        assert_eq!(table.window.map(|window| (window.total, window.offset)), Some((entries.len() as u32, 0)), "the stamp carries the full extent, so the host pages the rest (S18's served-capacity cap)");
        for row_node in node.children.iter() {
            assert_eq!(row_node.children.len() as u64, fixture["expect"]["rowChildren"].as_u64().expect("row children"), "{}: cells and row actions are props, never child records", row_node.key.as_str());
            let Component::TableRow(props) = &row_node.component else { panic!("expected TableRow") };
            assert_eq!(serde_json::Value::from(props.cells.iter().map(|cell| cell.as_str()).collect::<Vec<_>>()), row["cells"], "cells read back as the fixture's");
            let read_back = props.row_actions.iter().map(|action| serde_json::json!({ "icon": action.icon.as_str(), "label": action.label.as_ref().map(|label| label.0.as_str()), "verb": action.verb.as_str() })).collect::<Vec<_>>();
            assert_eq!(serde_json::Value::from(read_back), row["actions"], "every row action keeps its icon, accessible label and verb");
            let target = props.target.as_ref().expect("the row's one target");
            assert_eq!((target.scope.as_str(), target.activation.as_ref().map(|verb| verb.as_str())), (controller.as_str(), row["activation"].as_str()), "the target names the controller and the activation verb");
            assert_eq!(target.args.as_ref().map(|args| args.len()), Some(1), "one argument map, shared by every verb");
        }
    }

    #[semio_framework_async_macros::async_test]
    async fn tree_kit_renders_nested_items() {
        let view = TreeView { roots: vec![TreeNodeView { id: "root".into(), label: "Root".into(), children: vec![TreeNodeView { id: "child".into(), label: "Child".into(), children: Vec::new() }] }] };
        let tree = TreeWindowKit::render(&view).expect("bounded fixture");
        assert!(matches!(tree.component, Component::Tree(_)));
        assert_eq!(tree.children.len(), 1);
        let section = &tree.children[0];
        assert!(matches!(section.component, Component::TreeSection(_)));
        let root_item = &section.children[0];
        assert_eq!(root_item.key.as_str(), "root");
        assert_eq!(root_item.children[0].key.as_str(), "child");
    }

    #[semio_framework_async_macros::async_test]
    async fn tree_kit_editable_rows_bind_stable_static_args_and_commit_the_value() {
        let view = TreeView { roots: vec![TreeNodeView { id: "root".into(), label: "Root".into(), children: Vec::new() }] };
        let mut arguments = UiMapBuilder::try_new().expect("map builder");
        arguments.try_insert("nodeId".into(), UiValue::Text(UiText::try_from_str("root").unwrap())).expect("node id");
        arguments.try_insert("revision".into(), UiValue::Text(UiText::try_from_str("abc").unwrap())).expect("revision");
        let mut args = Some(UiValue::Map(arguments.finish()));
        let tree = TreeWindowKit::render_editable_nodes_windowed(&view, &TreeWindows::unhosted(), "tree-editor", |path, _| {
            assert_eq!(path, "root");
            Some(EditableTreeNode::new("42", "set-node", args.take().expect("one materialized row")))
        })
        .expect("editable tree");
        let input = &tree.children[0].children[0].children[0];
        let Component::Input(props) = &input.component else { panic!("tree row carries input") };
        assert_eq!(props.value.as_str(), "42");
        let binding = input.bindings.iter().find(|binding| binding.trigger == Trigger::Commit).expect("commit binding");
        assert_eq!(binding.action.name.as_str(), "set-node");
        let UiValue::Map(arguments) = binding.args.as_ref().expect("static args") else { panic!("map args") };
        assert!(arguments.iter().any(|(key, value)| key.as_str() == "nodeId" && matches!(value, UiValue::Text(value) if value.as_str() == "root")));
        assert!(arguments.iter().any(|(key, value)| key.as_str() == "revision" && matches!(value, UiValue::Text(value) if value.as_str() == "abc")));
    }

    #[semio_framework_async_macros::async_test]
    async fn image_kit_renders_data_uri_from_base64() {
        let view = ImageView { width: 4, height: 2, mime: "image/png".into(), base64: "QUJD".into() };
        let node = ImageWindowKit::render(&view).expect("bounded fixture");
        let Component::Image(image) = node.component else { panic!("expected Image") };
        assert_eq!(image.src.as_str(), "data:image/png;base64,QUJD");
    }

    #[semio_framework_async_macros::async_test]
    async fn image_kit_renders_the_neutral_localized_unavailable_witness_without_unmounting() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🪟️window-kits/🖼️image/🧪️tests/🧫️fixtures/🚫️unavailable/🔣️.json")).expect("language-neutral fixture");
        for (locale, key) in [(Locale::En, "en"), (Locale::De, "de")] {
            let node = ImageWindowKit::render_unavailable(locale).expect("unavailable preview remains a renderable image window");
            assert_eq!(node.key.as_str(), fixture["windowKey"].as_str().unwrap());
            assert_eq!(node.children.len(), 1);
            let unavailable = &node.children[0];
            assert_eq!(unavailable.key.as_str(), fixture["unavailableNodeKey"].as_str().unwrap());
            let Component::Text(text) = &unavailable.component else { panic!("unavailable preview is explicit text") };
            assert_eq!(text.value.0.as_str(), fixture["labels"][key].as_str().unwrap());
        }
    }

    /// 🖼️ A composite larger than one `UiText` renders through pages instead of refusing the window.
    ///
    /// `UI_TEXT_MAX_BYTES` is 512, so a real composited PNG's `data:` URI never fitted the image node's
    /// `src` and EVERY raster viewer window died at assembly with `ui.fixed-capacity …
    /// image-window.source` — not only in tests, the pane's `Viewer` mode could not assemble at all
    /// (ticket 26/09/19/SEMIO-TECH-PLAY-GRID-WITH-EVERY-APP, raster §3). A payload whose size is a
    /// document property must page out of the doc, the way `scene_surface` pages a world scene's lanes.
    #[semio_framework_async_macros::async_test]
    async fn image_kit_pages_a_composite_larger_than_one_ui_text_out_of_the_doc() {
        let base64 = "Q".repeat(128 * UI_TEXT_MAX_BYTES);
        let view = ImageView { width: 512, height: 512, mime: "image/png".into(), base64: base64.clone() };
        let expected = format!("data:image/png;base64,{base64}");
        assert!(expected.len() > UI_TEXT_MAX_BYTES, "the fixture composite really is beyond one UiText");

        let node = ImageWindowKit::render(&view).expect("a composite beyond one UiText still assembles its window");
        assert_eq!(node.key.as_str(), ImageWindowKit::KIND_ID, "the window body key is unchanged by paging");
        assert_eq!(node.children.len(), 1, "the image owns one payload carrier");
        let Component::Image(image) = &node.component else { panic!("expected Image") };
        assert_eq!(image.source_body_bytes, Some(expected.len() as u32));
        assert_eq!(image.alt.as_ref().map(|alt| alt.0.as_str()), Some("PNG 512x512 px"));
        let carrier = node.children.get(0).expect("payload carrier");
        assert_eq!(carrier.key.as_str(), image.src.as_str());
        assert!(carrier.children.len() > 1, "the composite really is paged: one packed leaf holds UI_TEXT_MAX_BYTES * (1 + UI_FIXED_LIST_ITEMS) bytes, this fixture needs several");
        assert_eq!(semio_plugin_testing_instance_laws::built_carrier_text(carrier), expected, "the exact data URI reassembles out of the carrier's pages");
    }

    #[semio_framework_async_macros::async_test]
    async fn mesh_kit_renders_world3d_component_scene() {
        let view = MeshView { camera_json: "{}".into(), meshes_json: "[]".into(), instances_json: "[]".into(), selection_json: "[]".into() };
        let node = MeshWindowKit::render(&view, Locale::En).expect("bounded fixture");
        let Component::Surface(props) = node.component else { panic!("expected Surface") };
        let scene: semio_ui_scene::World3dScene = semio_ui_scene::decode(&props).expect("world_3d scene");
        assert_eq!(scene.camera_json.as_str(), "{}");
    }

    #[semio_framework_async_macros::async_test]
    async fn document_kit_renders_one_child_per_page() {
        let view = DocumentView { pages: vec![DocumentPage { text: "p1".into() }, DocumentPage { text: "p2".into() }] };
        let stack = DocumentWindowKit::render(&view, Locale::En).expect("bounded fixture");
        assert!(matches!(stack.component, Component::TreeSection(_)));
        assert_eq!(stack.children.len(), 2);
    }

    fn first_surface(node: &BuiltNode) -> Option<&BuiltNode> {
        matches!(node.component, Component::Surface(_)).then_some(node).or_else(|| node.children.iter().find_map(first_surface))
    }

    #[semio_framework_async_macros::async_test]
    async fn document_kit_declares_required_address_revision_and_text_arguments() {
        let definition = DocumentWindowKit::editable_window_kind();
        let action = definition.actions.first().expect("set-page action");
        assert!(!action.in_palette, "revision-addressed document edits are dispatched only by prefilled page controls");
        assert_eq!(action.args.iter().map(|argument| argument.id.as_str()).collect::<Vec<_>>(), ["page", "item", "revision", "text"]);
        assert!(action.args.iter().all(|argument| argument.required));
        assert!(matches!(&action.args[0].schema, semio_framework::ArgSchema::Number { integer: true, min: Some(0.0), .. }));
        assert!(matches!(&action.args[1].schema, semio_framework::ArgSchema::Number { integer: true, min: Some(0.0), .. }));
    }

    #[semio_framework_async_macros::async_test]
    async fn document_kit_editable_drafts_match_the_language_neutral_fixture() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🪟️window-kits/📃️document/🧪️tests/🧫️fixtures/✏️editable/🔣️.json")).expect("fixture json");
        for case in fixture["cases"].as_array().expect("cases") {
            let locale = match case["locale"].as_str() {
                Some("de") => Locale::De,
                Some("en") => Locale::En,
                other => panic!("unsupported fixture locale {other:?}"),
            };
            let page_index = case["page"].as_u64().expect("page") as u32;
            let item_index = case["item"].as_u64().expect("item") as u32;
            let text = case["text"].as_str().expect("text");
            assert_eq!(DocumentWindowKit::text_revision(text), case["revision"].as_str().expect("revision"));
            let page = match case.get("staticArguments") {
                Some(arguments) => EditableDocumentPage::with_arguments(page_index, item_index, text, serde_json::from_value(arguments.clone()).expect("typed static arguments")),
                None => EditableDocumentPage::new(page_index, item_index, text),
            };
            let node = DocumentWindowKit::render_editable_windowed(&EditableDocumentView { pages: vec![page], publication_revision: semio_ui_contract::UiPublicationRevision(18_364_758_544_493_064_720) }, &TreeWindows::unhosted(), locale)
                .expect("editable document");
            let surface = first_surface(&node).expect("prefilled draft surface");
            let Component::Surface(props) = &surface.component else { unreachable!() };
            let mut scene: semio_ui_scene::TextEditorScene = semio_ui_scene::decode(props).expect("text scene");
            for carrier in &surface.children {
                assert!(semio_ui_scene::SceneDoc::merge_lane(&mut scene, carrier.key.as_str(), semio_plugin_testing_instance_laws::built_carrier_text(carrier)));
            }
            assert_eq!(scene.buffer, text);
            let settings: serde_json::Value = serde_json::from_str(scene.settings_json.as_deref().expect("draft settings")).expect("settings json");
            assert_eq!(settings["readOnly"], false);
            assert_eq!(settings["editAction"], "set-page");
            assert_eq!(settings["editArgument"], "text");
            assert_eq!(settings["commit"], "explicit");
            assert_eq!(settings["publicationRevision"], "18364758544493064720");
            match case.get("staticArguments") {
                Some(arguments) => assert_eq!(&settings["editArguments"], arguments),
                None => {
                    assert_eq!(settings["editArguments"]["page"], page_index);
                    assert_eq!(settings["editArguments"]["item"], item_index);
                    assert_eq!(settings["editArguments"]["revision"], case["revision"]);
                }
            }
            assert_eq!(settings["applyLabel"], case["labels"]["apply"]);
            assert_eq!(settings["discardLabel"], case["labels"]["discard"]);
            assert_eq!(settings["cancelLabel"], case["labels"]["cancel"]);
            assert!(settings["conflictLabel"].as_str().is_some_and(|label| !label.is_empty()));
            assert!(settings["failedLabel"].as_str().is_some_and(|label| !label.is_empty()));
        }
    }

    #[semio_framework_async_macros::async_test]
    async fn document_kit_pages_long_unicode_text_without_losing_later_pages() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../🔨️modules/🖱️ui/🎬️scene/🧪️tests/🧫️fixtures/🚚️text-editor-lanes/🔣️.json")).unwrap();
        let case = &fixture["cases"][2];
        let source = case["text"].as_str().unwrap().repeat(case["repeat"].as_u64().unwrap() as usize);
        let view = DocumentView { pages: (0..500).map(|index| DocumentPage { text: index.to_string() }).collect() };
        let state = ViewModel {
            tree_windows: vec![TreeWindowRequest { body_key: "body".into(), node_key: DocumentWindowKit::KIND_ID.into(), open: Some(true), offset: 400, rows: 10 }],
            ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)
        };
        let node = DocumentWindowKit::render_windowed(&view, &TreeWindows::for_body(&state, "body"), Locale::En).expect("large document page range");
        let Component::TreeSection(props) = &node.component else { panic!("windowed pages") };
        assert_eq!(props.window.map(|window| (window.total, window.offset)), Some((500, 400)));
        assert_eq!(node.children.len(), 10);
        assert_eq!(node.children.get(0).unwrap().key.as_str(), "page-400");
        let first = DocumentWindowKit::render(&DocumentView { pages: vec![DocumentPage { text: source }] }, Locale::En).expect("long first page");
        assert_eq!(first.children.len(), 1);
        assert!(!first.children.get(0).unwrap().children.is_empty());
    }

    #[semio_framework_async_macros::async_test]
    async fn media_kit_renders_localized_revision_bound_transport_props() {
        let view = MediaView {
            duration_ms: Some(60_000),
            position_ms: 61_000,
            selection_start_ms: Some(1_000),
            selection_end_ms: Some(70_000),
            kind: MediaKind::Video,
            media_type: "video/mp4".into(),
            revision: "9007199254740993".into(),
            locale: Locale::De,
            resource: Some(MediaResource {
                controller_id: "s.stdio.mp4@isobmff/*#editor".into(),
                app_instance_id: 23,
                parent_document_id: "document-mp4-1".into(),
                output_port: MEDIA_PLAYBACK_OUTPUT_PORT.into(),
                revision: "9007199254740993".into(),
                generation: "9007199254740995".into(),
                variant: u32::MAX,
                    }),
            capability: MediaCapabilityStatus::Loading,
            capability_reason: None,
            host_content_height: 360.0,
            trim: None,
        };
        let exportable = MediaWindowKit::render_exportable(&view, Some("window-42"), "Save").expect("exportable fixture");
        let export = exportable.children.get(1).expect("export button");
        let binding = export.bindings.iter().find(|binding| binding.trigger == Trigger::Activate).expect("export binding");
        assert_eq!(binding.action.scope.as_str(), "s.stdio.mp4@isobmff/*#editor");
        assert_eq!(binding.action.name.as_str(), semio_framework::EXPORT_PLAYBACK_FILE_ACTION_ID);
        let args = serde_json::to_value(binding.args.as_ref().unwrap()).expect("export arguments serialize");
        assert_eq!(args["windowId"], "window-42");
        assert_eq!(args["parentDocumentId"], "document-mp4-1");
        assert_eq!(args["revision"], "9007199254740993");
        assert_eq!(args["generation"], "9007199254740995");
        assert_eq!(args["variant"], u32::MAX);
        let node = MediaWindowKit::render(&view).expect("bounded fixture");
        let Component::Extension(extension) = node.component else { panic!("expected Extension") };
        assert_eq!(extension.extension.as_str(), MEDIA_TRANSPORT_EXTENSION_ID);
        let props = serde_json::to_value(extension.props).expect("media props serialize");
        assert_eq!(props["positionMs"], 60_000);
        assert_eq!(props["selectionEndMs"], 60_000);
        assert_eq!(props["labels"]["play"], "Wiedergabe");
        assert_eq!(props["resource"]["revision"], "9007199254740993");
        assert_eq!(props["resource"]["parentDocumentId"], "document-mp4-1");
        assert_eq!(props["resource"]["generation"], "9007199254740995");
        assert_eq!(props["resource"]["variant"], u32::MAX);
    }
}
