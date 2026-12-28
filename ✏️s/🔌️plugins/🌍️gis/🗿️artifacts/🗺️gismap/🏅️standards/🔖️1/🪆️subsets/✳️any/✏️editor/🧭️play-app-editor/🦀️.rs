//! 🧭️ Editor impl of the GIS 2D play app: the context menu, the dispatch-only artifact editor surface and the window actions. See [`super`].

use super::*;
use crate::standards::v1::subsets::any::map_composition::GisMapMembers;
use semio_framework_2d_compute::EngineHandles;
#[path = "../📤️map-export/🦀️.rs"]
mod map_export;
use map_export::{MapMedia, StructuredMediaExport, StructuredMediaExportFactory};

//#region 🔖️Gis2dPlayApp
/// 🧬️ Admits one complete map file inside the import tool's wire bound.
fn command_wire_maximum(command: &Gis2dCommand) -> usize {
    match command {
        Gis2dCommand::ImportMapFileContent(_) => transfer::MAX_WIRE_BYTES,
        _ => semio_plugin::RUNTIME_COMMAND_WIRE_MAXIMUM,
    }
}

/// 🕹️ `interactionSelect` args for a single-feature pick against the `"features"` domain's
/// `"feature"` granularity — the generic replacement for the deleted bespoke `setFeatureSelection`
/// action (ticket 26/08/14/FIRST-CLASS-HOVER-AND-SELECTION-MECHANISM).
fn select_feature_action_args(feature_id: &str) -> semio_framework_value::DslValue {
    let targets = semio_framework_pack_json::json!([{ "granularity": GIS2D_FEATURE_GRANULARITY, "id": feature_id }]).to_string();
    semio_framework_value::DslValue::object([
        ("domainId".to_string(), semio_framework_value::DslValue::String(GIS2D_INTERACTION_DOMAIN.to_string())),
        ("targets".to_string(), semio_framework_value::DslValue::String(targets)),
        ("merge".to_string(), semio_framework_value::DslValue::String("replace".to_string())),
        ("method".to_string(), semio_framework_value::DslValue::String("pick".to_string())),
    ])
}

/// 🖱️ On-demand GIS tiled-map context menu from feature hit-test and selection — grouped
/// disclosure via `Menu::of(registry, view_state)`; `organize_context_menu` (run automatically at the
/// `VcsArtifactApp::context_menu` funnel) sorts the declared `.group(...)` rows into
/// `RIBBON_PARENT_CATEGORIES` taxonomy order and inserts the pre-destructive separator itself.
///
/// 🕹️ `selected_ids` is the live `"features"` domain selection when this is reached through
/// `context_menu_with_request_context`, and empty through the interaction-less `context_menu` twin —
/// it decides whether `clearSelection` renders enabled and whether a delete addresses the whole selection.
async fn gis2d_context_menu_items(registry: &semio_plugin::AppActionRegistry, view_state: &semio_plugin::ViewModel, surface: Option<&semio_plugin::ContextMenuSurfaceTarget>, selected_ids: &[String], document: &GisMapSnapshot) -> Vec<semio_plugin::ContextMenuItemSpec> {
    let hits = surface.map_or(&[][..], |s| s.hits.as_slice());
    let joinable = document.routes.iter().filter(|route| selected_ids.contains(&route.id)).count() == 2;
    let shaped = document.routes.iter().chain(&document.regions).any(|feature| selected_ids.contains(&feature.id));
    let combinable = document.regions.iter().filter(|region| selected_ids.contains(&region.id)).count() > 1;
    let feature = hits.iter().find(|h| h.domain == "feature" || h.domain == "position" || h.domain == "route" || h.domain == "region");
    if let Some(feature) = feature {
        let (kind, collection) = match feature.domain.as_str() {
            "route" => ("route", "routes"),
            "region" => ("region", "regions"),
            _ => ("position", "positions"),
        };
        let id = semio_framework_value::DslValue::String(feature.id.clone());
        let mut menu = Menu::of(registry, view_state)
            .action_args(INTERACTION_SELECT_ACTION_ID, select_feature_action_args(&feature.id))
            .action_args("focusFeature", semio_framework_value::DslValue::object([("featureId".to_string(), id.clone()), ("featureKind".to_string(), semio_framework_value::DslValue::String(kind.to_string()))]));
        if kind == "position" {
            menu = menu.action_args("openSource", semio_framework_value::DslValue::object([("featureId".to_string(), id.clone())]));
        }
        if selected_ids.contains(&feature.id) {
            menu = gis2d_colour_menu(menu.command("duplicateSelection"), view_state, document, selected_ids).command("resetSelectionStyle").action("fitSelection");
            menu = gis2d_geometry_menu(menu, view_state, shaped, combinable);
        }
        if joinable && selected_ids.contains(&feature.id) {
            menu = menu.command("joinRoutes");
        }
        let place = hits.iter().find(|hit| hit.domain == "coordinate").filter(|hit| parse_coordinate(&hit.id).is_some());
        let splittable = document.routes.iter().any(|route| route.id == feature.id && route.data.get("points").and_then(semio_framework_value::DslValue::as_array).is_some_and(|points| points.len() > 2));
        if let Some(place) = place.filter(|_| collection == "routes" && splittable) {
            menu = menu.item(semio_plugin::ContextMenuItemSpec {
                id: "splitRoute".into(),
                label: Some(semio_ui_locale::LocalizedLabel::native("Split Route Here", "Route hier teilen").resolve(view_state.terminology, view_state.locale).to_string()),
                icon: Some("scissors".into()),
                action: Some("splitRoute".into()),
                args: Some(semio_framework_value::DslValue::object([("featureId".to_string(), id.clone()), ("place".to_string(), semio_framework_value::DslValue::String(place.id.clone()))])),
                ..Default::default()
            });
        }
        return if selected_ids.len() > 1 && selected_ids.contains(&feature.id) {
            menu.destructive_command("deleteSelection").build()
        } else {
            menu.item(semio_plugin::ContextMenuItemSpec {
                id: "deleteFeature".into(),
                label: Some(semio_ui_locale::LocalizedLabel::native("Delete Feature", "Objekt löschen").resolve(view_state.terminology, view_state.locale).to_string()),
                icon: Some("trash-2".into()),
                action: Some("deleteFeature".into()),
                args: Some(semio_framework_value::DslValue::object([("collection".to_string(), semio_framework_value::DslValue::String(collection.to_string())), ("featureId".to_string(), id)])),
                destructive: Some(true),
                ..Default::default()
            })
            .build()
        };
    }
    let mut menu = Menu::of(registry, view_state);
    if let Some((lon, lat)) = hits.iter().find(|hit| hit.domain == "coordinate").and_then(|hit| parse_coordinate(&hit.id)) {
        let text = |english: &str, german: &str| semio_ui_locale::LocalizedLabel::native(english, german).resolve(view_state.terminology, view_state.locale).to_string();
        menu = menu.submenu("addFeatureHere", text("Add Here", "Hier hinzufügen"), "plus", |nested| {
            [("positions", "addPositionHere", "Position", "Position", "map-pin"), ("routes", "addRouteHere", "Route", "Route", "route"), ("regions", "addRegionHere", "Region", "Region", "hexagon")]
                .into_iter()
                .fold(nested, |nested, (collection, row, english, german, icon)| {
                    nested.item(semio_plugin::ContextMenuItemSpec {
                        id: row.into(),
                        label: Some(text(english, german)),
                        icon: Some(icon.into()),
                        action: Some("addFeature".into()),
                        args: Some(semio_framework_value::DslValue::object([
                            ("collection".to_string(), semio_framework_value::DslValue::String(collection.to_string())),
                            ("lon".to_string(), semio_framework_value::DslValue::float(lon)),
                            ("lat".to_string(), semio_framework_value::DslValue::float(lat)),
                        ])),
                        ..Default::default()
                    })
                })
        });
    }
    menu = gis2d_colour_menu(gis2d_select_menu(menu.action("selectAll"), view_state, document), view_state, document, selected_ids).action("fitWorld").destructive("clearSelection").when(selected_ids.is_empty(), |menu| menu.disabled_because(&semio_plugin::nothing_selected()));
    menu = menu.when(joinable, |menu| menu.command("joinRoutes"));
    menu.when(!selected_ids.is_empty(), |menu| gis2d_geometry_menu(menu.command("duplicateSelection").command("resetSelectionStyle").action("fitSelection"), view_state, shaped, combinable).destructive_command("deleteSelection")).build()
}

/// 🎨️ One row per attribute that colours at once; a context menu row cannot open the command's argument form.
fn gis2d_colour_menu<'a>(menu: Menu<'a>, view_state: &semio_plugin::ViewModel, document: &GisMapSnapshot, selected_ids: &[String]) -> Menu<'a> {
    let text = |english: &str, german: &str| semio_ui_locale::LocalizedLabel::native(english, german).resolve(view_state.terminology, view_state.locale).to_string();
    let offered = quick_colourings(document, selected_ids);
    menu.when(!offered.is_empty(), |menu| {
        menu.submenu("colourByAttribute", text("Colour by Attribute", "Nach Attribut färben"), "paintbrush", |nested| {
            offered.into_iter().fold(nested, |nested, (name, mode)| {
                let how = if mode == "quantile" { text("5 classes", "5 Klassen") } else { text("categories", "Kategorien") };
                nested.item(semio_plugin::ContextMenuItemSpec {
                    id: format!("colourByAttribute.{name}"),
                    label: Some(format!("{name} ({how})")),
                    action: Some("colourByAttribute".into()),
                    args: Some(semio_framework_value::DslValue::object([
                        ("attribute".to_string(), semio_framework_value::DslValue::String(name)),
                        ("mode".to_string(), semio_framework_value::DslValue::String(mode.to_string())),
                        ("classes".to_string(), semio_framework_value::DslValue::float(5.0)),
                    ])),
                    ..Default::default()
                })
            })
        })
    })
}

/// 🎯️ Attribute, then value: each row selects the features holding it.
fn gis2d_select_menu<'a>(menu: Menu<'a>, view_state: &semio_plugin::ViewModel, document: &GisMapSnapshot) -> Menu<'a> {
    let text = |english: &str, german: &str| semio_ui_locale::LocalizedLabel::native(english, german).resolve(view_state.terminology, view_state.locale).to_string();
    let offered = quick_selections(document);
    menu.when(!offered.is_empty(), |menu| {
        menu.submenu("selectByAttribute", text("Select by Attribute", "Nach Attribut auswählen"), "list-filter", |nested| {
            offered.into_iter().fold(nested, |nested, (name, values)| {
                nested.submenu(format!("selectByAttribute.{name}"), name.clone(), "tag", |rows| {
                    values.into_iter().fold(rows, |rows, value| {
                        let written = value.text();
                        let shown = match value {
                            attributes::classify::Attribute::Flag(true) => text("Yes", "Ja"),
                            attributes::classify::Attribute::Flag(false) => text("No", "Nein"),
                            _ => written.clone(),
                        };
                        rows.item(semio_plugin::ContextMenuItemSpec {
                            id: format!("selectByAttribute.{name}.{written}"),
                            label: Some(shown),
                            action: Some("selectByAttribute".into()),
                            args: Some(semio_framework_value::DslValue::object([
                                ("attribute".to_string(), semio_framework_value::DslValue::String(name.clone())),
                                ("operator".to_string(), semio_framework_value::DslValue::String("equals".to_string())),
                                ("value".to_string(), semio_framework_value::DslValue::String(written)),
                            ])),
                            ..Default::default()
                        })
                    })
                })
            })
        })
    })
}

/// 📏️ One row per usual length in metres; the action list takes any other length.
fn gis2d_metres_menu<'a>(menu: Menu<'a>, view_state: &semio_plugin::ViewModel, command: &'static str, argument: &'static str, (english, german): (&str, &str), icon: &'static str, metres: [u32; 4]) -> Menu<'a> {
    let label = semio_ui_locale::LocalizedLabel::native(english, german).resolve(view_state.terminology, view_state.locale).to_string();
    menu.submenu(command, label, icon, |nested| {
        metres.into_iter().fold(nested, |nested, metres| {
            nested.item(semio_plugin::ContextMenuItemSpec {
                id: format!("{command}.{metres}"),
                label: Some(if metres < 1000 { format!("{metres} m") } else { format!("{} km", metres / 1000) }),
                action: Some(command.into()),
                args: Some(semio_framework_value::DslValue::object([(argument.to_string(), semio_framework_value::DslValue::float(f64::from(metres)))])),
                ..Default::default()
            })
        })
    })
}

/// 📐️ The geometry commands the selection allows, in their own submenu.
fn gis2d_geometry_menu<'a>(menu: Menu<'a>, view_state: &semio_plugin::ViewModel, shaped: bool, combinable: bool) -> Menu<'a> {
    let label = semio_ui_locale::LocalizedLabel::native("Geometry", "Geometrie").resolve(view_state.terminology, view_state.locale).to_string();
    menu.submenu("geometry", label, "shapes", |nested| {
        let nested = gis2d_metres_menu(nested, view_state, "bufferSelection", "distance", ("Buffer Selection", "Puffer um Auswahl"), "circle-dashed", [10, 100, 1000, 10000]).command("hullSelection").command("centroidSelection");
        let nested = nested.when(shaped, |nested| gis2d_metres_menu(nested, view_state, "simplifySelection", "tolerance", ("Simplify Selection", "Auswahl vereinfachen"), "spline", [1, 10, 100, 1000]));
        nested.when(combinable, |nested| nested.command("uniteSelection").command("intersectSelection").command("subtractSelection"))
    })
}

/// 🧭️ The `"<lon>,<lat>"` id of the map surface's `coordinate` hit, when it names a place on the globe.
fn parse_coordinate(id: &str) -> Option<(f64, f64)> {
    let (lon, lat) = id.split_once(',')?;
    let (lon, lat) = (lon.parse::<f64>().ok()?, lat.parse::<f64>().ok()?);
    ((-180.0..=180.0).contains(&lon) && (-90.0..=90.0).contains(&lat)).then_some((lon, lat))
}

/// ⏳️ `panel` under the status and Cancel control of each running operation.
fn with_operation_progress(panel: semio_plugin::BuiltNode, operations: &[semio_plugin::ArtifactOperationProgress], locale: semio_ui_locale::Locale) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    use semio_plugin::{Buildable, HasBase, HasChildren};
    if operations.is_empty() {
        return Ok(panel);
    }
    let admission = || semio_plugin::PluginAssemblyError::new("ui.fixed-capacity", "gis operation progress admission failed");
    let progress = semio_plugin::app::operation_progress::operation_progress_controls(operations, GIS2D_PLAY_APP_ID, locale)?;
    semio_ui_contract::column().try_id("gis2d-play-document.with-progress").map_err(|_| admission())?.try_children([progress, panel]).map_err(|_| admission())?.try_build().map_err(|_| admission())
}

impl Gis2dPlayApp {
    /// 🖼️ The one render implementation both trait entry points share.
    fn render_body(body_key: &str, doc: &ArtifactView<'_, GisMapSnapshot>, cfg: &ConfigView<'_, NoConfig>, view_state: &semio_plugin::ViewModel, interaction: &Gis2dInteractionSnapshot) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {
        let config = &map_config::current(cfg);
        let labels = gis2d_labels(view_state);
        match body_key {
            map::GIS2D_PLAY_BODY_COMPOSITE => map::render(doc.snapshot, config, interaction, view_state).map(semio_plugin::built_to_component_tree),
            document_panel::GIS2D_PLAY_BODY_ARTIFACT => document_panel::render(doc.snapshot, config, labels, &semio_plugin::TreeWindows::for_body(view_state, document_panel::GIS2D_PLAY_BODY_ARTIFACT)).and_then(|node| with_operation_progress(node, doc.operations(), view_state.locale)).map(semio_plugin::built_to_component_tree),
            catalogue_panel::GIS2D_PLAY_BODY_CATALOGUE => catalogue_panel::render(labels, &semio_plugin::TreeWindows::for_body(view_state, catalogue_panel::GIS2D_PLAY_BODY_CATALOGUE)).map(semio_plugin::built_to_component_tree),
            table_panel::GIS2D_PLAY_BODY_TABLE => table_panel::render(doc.snapshot, config, labels).map(semio_plugin::built_to_component_tree),
            inspection_panel::GIS2D_PLAY_BODY_INSPECTION => inspection_panel::render(doc.snapshot, config, interaction, labels, &semio_plugin::TreeWindows::for_body(view_state, inspection_panel::GIS2D_PLAY_BODY_INSPECTION)).map(semio_plugin::built_to_component_tree),
            _ => semio_plugin::built_text_to_component_tree(Label::data(semio_ui_locale::LocalizedLabel::native(&format!("Unknown body: {body_key}"), &format!("Unbekannter Inhalt: {body_key}")).resolve(view_state.terminology, view_state.locale))),
        }
    }
}

impl ArtifactEditor for Gis2dPlayApp {
    /// ⏳️ A long save shows its progress in the document panel.
    fn operation_progress_scope() -> semio_plugin::kernel::UiDirtyScope {
        semio_plugin::kernel::UiDirtyScope::Partial { window_bodies: Vec::new(), panel_bodies: vec![document_panel::GIS2D_PLAY_BODY_ARTIFACT.into()], utilities: false, tools: false, engagements: false, measures: false, labels: false }
    }
    /// 📚️ Artifact catalogue stamped by `PluginBuilder::editor` onto the navbar dropdown.
    fn examples() -> Vec<semio_plugin::ExampleSource> {
        vec![crate::examples::demo::source(), crate::examples::hiking::source()]
    }
    /// 🧩️ Composes `s.stdio.semio@v1/*` children, so every bundle of this surface opens them through the same roster.
    type Members = GisMapMembers;
    type Snapshot = GisMapSnapshot;
    type Mutation = GisMapMutation;
    type Config = NoConfig;
    type ConfigMutation = NoConfigMutation;
    type Draft = NoDraft;
    type DraftMutation = NoDraftMutation;
    type Presence = semio_plugin::NoPresence;
    type PresenceMutation = semio_plugin::NoPresenceMutation;
    type Transient = semio_plugin::NoTransient;
    type TransientMutation = semio_plugin::NoTransientMutation;

    type Command = Gis2dCommand;

    const DIALECT: Dialect = crate::GISMAP_DIALECT;
    const DOCUMENT_SCHEMA: &'static str = GIS_MAP_SCHEMA;

    fn document_store_owners_source_demands() -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        semio_plugin::cold_replay_document_store_owners_source_demands::<Self::Snapshot, Self::Mutation>()
    }

    fn build_document_store_owners(grant: semio_framework_value::RetainedCloneGrant) -> Option<Result<(
        store::os_store::document_store_owners::DocumentStoreOwners<Self::Snapshot, Self::Mutation>,
        semio_framework_value::RetainedCloneProgress,
    ), store::os_store::document_store_owners::DocumentStoreOwnersAdmissionError<Self::Snapshot, Self::Mutation>>> {
        Some(semio_plugin::cold_replay_document_store_owners::<Self::Snapshot, Self::Mutation>(grant).map(|(mut owners, progress)| {
            owners.operation_wire = owners.operation_wire.with_original_target(|operation| Some(operation)).with_original_receiving();
            (owners, progress)
        }))
    }

    fn build_artifact_store_one_item_preparation_factory() -> Option<std::sync::Arc<dyn store::os_store::one_item_publication::ArtifactStoreOneItemPreparationFactory<Self::Snapshot, Self::Mutation>>> {
        Some(std::sync::Arc::new(Gis2dOneItemPreparationFactory::<Self::Snapshot, Self::Mutation>::default()))
    }

    fn bounded_first_step_tool_proofs() -> Vec<semio_plugin::ArtifactBoundedFirstStepProof> {
        let mut proofs = Gis2dRetainedCommandJobFactory::proofs();
        proofs.extend(MapFileImportJobFactory::proofs());
        proofs.extend(MapFileExportJobFactory::proofs());
        proofs
    }

    fn fault_notices() -> &'static [(&'static str, semio_ui_locale::LocalizedLabel)] {
        static NOTICES: std::sync::LazyLock<Vec<(&'static str, semio_ui_locale::LocalizedLabel)>> = std::sync::LazyLock::new(|| transfer::fault_notices().iter().cloned().chain(features::fault_notices()).chain(attributes::fault_notices()).collect());
        NOTICES.as_slice()
    }

    fn clipboard_media_type() -> Option<MediaType> {
        Some(transfer::clipboard_media_type())
    }

    fn copy_fragment(doc: &ArtifactView<'_, GisMapSnapshot>, _cfg: &ConfigView<'_, NoConfig>, interaction: &InteractionView<'_>) -> Result<semio_plugin::kernel::ClipboardFragment, semio_plugin::kernel::ClipboardError> {
        transfer::copy_fragment(doc.snapshot, &interaction.selection(GIS2D_INTERACTION_DOMAIN).ids)
    }

    fn cut_operations(doc: &ArtifactView<'_, GisMapSnapshot>, _cfg: &ConfigView<'_, NoConfig>, interaction: &InteractionView<'_>) -> Vec<GisMapMutation> {
        delete_features(doc.snapshot, &interaction.selection(GIS2D_INTERACTION_DOMAIN).ids).artifact_mutations
    }

    fn paste_operations(doc: &ArtifactView<'_, GisMapSnapshot>, fragment: &semio_plugin::kernel::ClipboardFragment, _placement: &semio_plugin::kernel::PastePlacement) -> Result<Vec<GisMapMutation>, semio_plugin::kernel::ClipboardError> {
        transfer::paste_operations(doc.snapshot, fragment)
    }

    fn import_maximum_bytes(action: &str) -> usize {
        if action == transfer::FILE_ACTION { transfer::MAX_PAYLOAD_BYTES } else { semio_framework::kernel::IMPORT_STAGING_MAXIMUM_BYTES }
    }

    fn original_action_command_producer() -> Option<&'static dyn semio_plugin::ArtifactOriginalCommandProducerFactory<Self::Command>> {
        Some(&semio_plugin::OriginalActionCommandBridge(Self::command_from_action, command_wire_maximum))
    }

    fn register_tool_job_factories(registry: &mut ArtifactToolFactoryRegistry<'_, EditorApp<Self>>) -> Result<(), Fault> {
        let controller_id = registry.controller_id().to_string();
        registry.register(Gis2dRetainedCommandJobFactory::new(&controller_id))?;
        registry.register(MapFileImportJobFactory::new(&controller_id))?;
        registry.register(MapFileExportJobFactory::new(&controller_id))?;
        registry.register(StructuredMediaExportFactory::<MapMedia>::new(&controller_id))
    }

    fn build_media_export_job(request: &mut Option<semio_plugin::ArtifactMediaExportJobRequest<EditorApp<Self>>>, output: &mut Option<Box<dyn semio_plugin::ArtifactReservedJob + Send>>, construction: &mut semio_plugin::MediaConstruction, cx: &mut semio_plugin::__job::StepContext<'_>) -> Result<bool, semio_plugin::__job::OriginalTurnFailure> {
        StructuredMediaExport::<MapMedia>::admit(request, output, construction, cx)
    }

    fn build_tool_job(request: &mut Option<ArtifactOwnedToolJobRequest<EditorApp<Self>>>, output: &mut Option<semio_plugin::ErasedToolJob>, _construction:&mut semio_plugin::__job::OriginalConstructionAdmission,cx: &mut semio_plugin::__job::StepContext<'_>) -> Result<bool, semio_plugin::__job::OriginalTurnFailure> {
        let original = request.as_ref().ok_or_else(|| semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "original retained producer request is absent"))?;
        if !GIS2D_RETAINED_TOOL_IDS.contains(&original.tool_id.as_str()) && ![transfer::FILE_ACTION, transfer::EXPORT_ACTION].contains(&original.tool_id.as_str()) {
            return Ok(false);
        }
        if original.command.command_id() != original.tool_id {
            return Err(semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "the gis map command does not match its exact registered tool or exceeds its declared extent").into());
        }
        let tool_id = original.command.command_id();
        if tool_id == transfer::EXPORT_ACTION {
            return semio_plugin::retained_command::producer::admit_retained_tool_producer(request, output, cx, Gis2dCommand::command_id, GIS2D_RETAINED_RAW_BYTES, GIS2D_RETAINED_WORK_ITEMS, false, |_| export_map_file::Work::default());
        }
        if let Some(tool_id) = GEOMETRY_TOOL_IDS.into_iter().find(|geometry| *geometry == tool_id) {
            return semio_plugin::retained_command::producer::admit_retained_tool_producer(request, output, cx, Gis2dCommand::command_id, GIS2D_RETAINED_RAW_BYTES, GIS2D_RETAINED_WORK_ITEMS, false, |_| GisGeometryWork::new(tool_id));
        }
        if tool_id == transfer::FILE_ACTION {
            return semio_plugin::retained_command::producer::admit_retained_tool_producer(request, output, cx, Gis2dCommand::command_id, transfer::MAX_WIRE_BYTES, GIS2D_RETAINED_WORK_ITEMS, false, |_| GisImportWork::new());
        }
        semio_plugin::retained_command::producer::admit_retained_tool_producer(request, output, cx, Gis2dCommand::command_id, GIS2D_RETAINED_RAW_BYTES, GIS2D_RETAINED_WORK_ITEMS, false, |request| GisMapWindowWork::new(tool_id))
    }

    fn build_envelope_decode_owner_bundle() -> Option<store::os_store::owned_schema_decode::ArtifactEnvelopeDecodeOwnerBundle<Self::Snapshot, Self::Mutation>> {
        Some(crate::host::owned::gis_map_envelope_decode_owner_bundle())
    }

    fn build_document_store_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<store::ArtifactStore<Self::Snapshot, Self::Mutation>>>> {
        Some(Box::new(semio_plugin::ArtifactDocumentStoreDisposer::<Self::Snapshot, Self::Mutation>::new()))
    }

    fn build_transient_local_root_retirement_factory() -> Option<std::sync::Arc<dyn store::SnapshotRetirementFactory<Self::Transient>>> {
        Some(semio_plugin::no_transient_local_root_retirement_factory())
    }

    fn register_window_config_owners(registry: &mut semio_plugin::WindowConfigOwnerRegistry) -> Result<(), Fault> {
        map_config::register(registry)
    }

    fn reference_birth()->Option<fn()->Result<GisMapSnapshot,semio_plugin::Fault>>{Some(||{
        Ok(crate::standards::v1::subsets::any::io::text::snapshot::default_document())
    })}

    fn child_restore_projection(snapshot: &Self::Snapshot) -> Result<semio_framework_composition_admission::ChildRestoreProjection<'_>, Fault> {
        semio_framework_composition_admission::ChildRestoreProjection::from_snapshot(snapshot).map_err(|error| Fault::from(format!("gis map child projection failed: {error}")))
    }

    fn genesis_child_pack(snapshot: &Self::Snapshot, slot: &str, child_id: &str) -> Result<Option<Vec<u8>>,semio_framework_value::ValueError> {
 Ok((||{
        crate::standards::v1::subsets::any::map_composition::genesis_gis_map_child_pack(snapshot, slot, child_id)
    
})())
}

    /// 🔌️ `features:in`/`map:out` (WORKFLOWS-END-TO-END-TYPED-PORTS Wave 2 port recipe) plus the
    /// implicit document ports.
    fn io() -> Option<AppIo> {
        Some(gis2d_io())
    }

    /// 🎞️ `map:out` (see `gis2d_map_media` in `🔖️Io` below) plus the inherited
    /// `document:out` default (the pack of `doc.snapshot`, replicated inline — overriding
    /// `export_media` shadows the trait's provided body for every port on this app, not just the new one).
    fn export_media(port: &str, doc: &ArtifactView<'_, GisMapSnapshot>) -> Result<Media, MediaError> {
        match port {
            "map:out" => Ok(gis2d_map_media(doc.snapshot)),
            "artifact:out" => {
                let media_type = Self::io().map_or(MediaType { class: MediaClass::Data, form: MediaForm::Value }, |io| io.artifact_media_type);
                let bytes = doc.snapshot.encode_pack();
                Ok(Media { media_type, payload: MediaPayload::Structured { schema: Self::DOCUMENT_SCHEMA.to_string(), json: store::pack_rt::pack_value_to_base64(&bytes) } })
            }
            _ => Err(MediaError::NotImplemented),
        }
    }

    /// 🎞️ `features:in` makes an incoming `{positions,routes,regions}` descriptor the document's feature collections
    /// (a generic vector-features sink — not pinned to `2d.map`, so a `draw`/another `gis2d`'s producer both work)
    /// through per-feature operations, so history survives and one undo restores the map; `artifact:in` loads a whole
    /// document (replicated inline for the same reason as `export_media`).
    fn import_media(port: &str, media: &Media, doc: &ArtifactView<'_, GisMapSnapshot>) -> Result<Emit<GisMapMutation, NoConfigMutation, Self::DraftMutation>, MediaError> {
        match port {
            "features:in" => {
                let MediaPayload::Structured { json, .. } = &media.payload else {
                    return Err(MediaError::Payload(port.to_string(), "features:in only accepts a Structured JSON payload".into()));
                };
                let incoming = gis_map_document_from_descriptor_json(json);
                let collections = [("positions", &doc.snapshot.positions, &incoming.positions), ("routes", &doc.snapshot.routes, &incoming.routes), ("regions", &doc.snapshot.regions, &incoming.regions)];
                Ok(Emit::mutations(collections.into_iter().flat_map(|(collection, before, after)| features::collection_patch_operations(collection, before, after)).collect()))
            }
            "artifact:in" => {
                let MediaPayload::Structured { json, .. } = &media.payload else {
                    return Err(MediaError::Payload(port.to_string(), "default document:in importer only accepts a Structured (base64 pack) payload".into()));
                };
                let bytes = store::pack_rt::pack_value_from_base64(json).map_err(|error| MediaError::Payload(port.to_string(), error.to_string()))?;
                let snapshot = <GisMapSnapshot as ArtifactPack>::decode_pack(&bytes).map_err(|error| MediaError::Payload(port.to_string(), error.to_string()))?;
                Ok(semio_plugin::app::document_load_emit(&snapshot, Self::DOCUMENT_SCHEMA))
            }
            _ => Err(MediaError::NotImplemented),
        }
    }

    /// ✅️ Select All reaches every feature of the map; layer picks have their own rows.
    fn interaction_select_all(doc: &ArtifactView<'_, GisMapSnapshot>, _view: Option<&semio_framework::ViewModel>, domain_id: &str, _selected: &[String]) -> Option<Vec<String>> {
        (domain_id == GIS2D_INTERACTION_DOMAIN).then(|| [&doc.snapshot.positions, &doc.snapshot.routes, &doc.snapshot.regions].into_iter().flatten().map(|feature| feature.id.clone()).collect())
    }

    /// 🪦️ What a step removed leaves the selection, so counts, menus and commands only name what the map holds; layer picks stay.
    fn interaction_live_ids(doc: &ArtifactView<'_, GisMapSnapshot>, domain_id: &str, ids: &[String]) -> Option<Vec<String>> {
        (domain_id == GIS2D_INTERACTION_DOMAIN).then(|| {
            let features = [&doc.snapshot.positions, &doc.snapshot.routes, &doc.snapshot.regions].into_iter().flatten().map(|feature| feature.id.as_str());
            let held: std::collections::HashSet<&str> = GIS_MAP_LAYER_IDS.iter().map(|(layer, _, _)| *layer).chain(features).collect();
            ids.iter().filter(|id| held.contains(id.as_str())).cloned().collect()
        })
    }

    fn command_id(command: &Gis2dCommand) -> &'static str {
        command.command_id()
    }

    /// 🎯️ Maps host action id + JSON args onto `Gis2dCommand` — React/wgpu still speak the
    /// stringly `{action,args}` wire; this is the typed-command bridge until those call sites send
    /// `OpBinary` bytes directly.
    fn command_from_action(action: &str, args: &mut Option<semio_framework_value::DslValue>, original_fault: &mut Option<Fault>) -> Result<Self::Command, Fault> {
        if let Some(fault) = original_fault.take() { return Err(fault); }
        if action == transfer::FILE_ACTION {
            return import_map_file_content::ImportMapFileContent::receive(args).map(Gis2dCommand::ImportMapFileContent);
        }
        let args = args.as_ref();
        let args = args.map_or(Value::Null, Value::from);
        let str_arg = |keys: &[&str]| -> Option<String> { keys.iter().find_map(|key| args.get(key).and_then(|value| value.as_str()).map(str::to_string)) };
        let string_list = |key: &str| -> Vec<String> { args.get(key).and_then(|value| value.as_array()).map(|rows| rows.iter().filter_map(|row| row.as_str().map(str::to_string)).collect()).unwrap_or_default() };
        let f64_arg = |keys: &[&str]| -> Option<f64> { keys.iter().find_map(|key| args.get(key).and_then(|value| value.as_f64())) };
        match action {
            "setActiveExample" => Ok(Gis2dCommand::SetActiveExample(set_active_example::SetActiveExample { example_id: str_arg(&["exampleId", "example_id", "value"]).unwrap_or_default() })),
            "patchPositions" => {
                Ok(Gis2dCommand::PatchPositions(patch_positions::PatchPositions { positions_json: str_arg(&["positionsJson", "positions_json"]).or_else(|| args.get("positions").map(ToString::to_string)).unwrap_or_default() }))
            }
            "patchRoutes" => Ok(Gis2dCommand::PatchRoutes(patch_routes::PatchRoutes {
                route_ids: {
                    let mut ids = string_list("routeIds");
                    if ids.is_empty() {
                        ids = string_list("route_ids");
                    }
                    ids
                },
                field: str_arg(&["field"]).unwrap_or_default(),
                value: str_arg(&["value"]).unwrap_or_default(),
            })),
            "patchRoute" => Ok(Gis2dCommand::PatchRoute(patch_route::PatchRoute { route_id: str_arg(&["routeId", "route_id"]).unwrap_or_default(), field: str_arg(&["field"]).unwrap_or_default(), value: str_arg(&["value"]).unwrap_or_default() })),
            "addFeature" => Ok(Gis2dCommand::AddFeature(add_feature::AddFeature {
                collection: str_arg(&["collection"]).unwrap_or_else(|| "positions".into()),
                label: str_arg(&["label"]).unwrap_or_default(),
                lon: f64_arg(&["lon"]).unwrap_or_default(),
                lat: f64_arg(&["lat"]).unwrap_or_default(),
                span: f64_arg(&["span"]).unwrap_or(GIS2D_DEFAULT_FEATURE_SPAN),
            })),
            "moveFeature" => Ok(Gis2dCommand::MoveFeature(move_feature::MoveFeature {
                collection: str_arg(&["collection"]).unwrap_or_else(|| "positions".into()),
                feature_id: str_arg(&["featureId", "feature_id"]).unwrap_or_default(),
                lon: f64_arg(&["lon"]).unwrap_or_default(),
                lat: f64_arg(&["lat"]).unwrap_or_default(),
            })),
            "renameFeature" => Ok(Gis2dCommand::RenameFeature(rename_feature::RenameFeature {
                collection: str_arg(&["collection"]).unwrap_or_else(|| "positions".into()),
                feature_id: str_arg(&["featureId", "feature_id"]).unwrap_or_default(),
                label: str_arg(&["label", "value"]).unwrap_or_default(),
            })),
            "setFeatureProperty" => Ok(Gis2dCommand::SetFeatureProperty(set_feature_property::SetFeatureProperty {
                collection: str_arg(&["collection"]).unwrap_or_else(|| "positions".into()),
                feature_id: str_arg(&["featureId", "feature_id"]).unwrap_or_default(),
                key: str_arg(&["key"]).unwrap_or_default(),
                value: str_arg(&["value"]).unwrap_or_default(),
            })),
            "deleteFeature" => Ok(Gis2dCommand::DeleteFeature(delete_feature::DeleteFeature {
                collection: str_arg(&["collection"]).unwrap_or_else(|| "positions".into()),
                feature_id: str_arg(&["featureId", "feature_id"]).unwrap_or_default(),
            })),
            "deleteSelection" => Ok(Gis2dCommand::DeleteSelection(delete_selection::DeleteSelection {})),
            "toggleLayerVisibility" => Ok(Gis2dCommand::ToggleLayerVisibility(toggle_layer_visibility::ToggleLayerVisibility { layer_id: str_arg(&["layerId", "layer_id"]).unwrap_or_default() })),
            "moveLayer" => Ok(Gis2dCommand::MoveLayer(move_layer::MoveLayer { layer_id: str_arg(&["layerId", "layer_id"]).unwrap_or_default(), direction: str_arg(&["direction"]).unwrap_or_default() })),
            "fitWorld" => Ok(Gis2dCommand::FitWorld(fit_world::FitWorld {})),
            "setCamera" => {
                let camera_json = str_arg(&["cameraJson", "camera_json"]).or_else(|| args.get("camera").map(|value| if value.is_string() { value.as_str().unwrap_or("{}").to_string() } else { value.to_string() })).unwrap_or_else(|| "{}".into());
                Ok(Gis2dCommand::SetCamera(set_camera::SetCamera { camera_json }))
            }
            "setRenderMode" => Ok(Gis2dCommand::SetRenderMode(set_render_mode::SetRenderMode { value: str_arg(&["value", "renderMode", "render_mode"]).unwrap_or_default() })),
            "setVectorStyle" => Ok(Gis2dCommand::SetVectorStyle(set_vector_style::SetVectorStyle { value: str_arg(&["value", "vectorStyle", "vector_style"]).unwrap_or_default() })),
            "setLodMode" => Ok(Gis2dCommand::SetLodMode(set_lod_mode::SetLodMode { value: str_arg(&["value", "lodMode", "lod_mode"]).unwrap_or_default() })),
            "focusFeature" => {
                Ok(Gis2dCommand::FocusFeature(focus_feature::FocusFeature { feature_id: str_arg(&["featureId", "feature_id"]).unwrap_or_default(), feature_kind: str_arg(&["featureKind", "feature_kind"]).unwrap_or_else(|| "position".into()) }))
            }
            "setLayerStrokeScale" => Ok(Gis2dCommand::SetLayerStrokeScale(set_layer_stroke_scale::SetLayerStrokeScale { layer_id: str_arg(&["layerId", "layer_id"]).unwrap_or_default(), value: f64_arg(&["value"]).unwrap_or(1.0) })),
            "openSource" => Ok(Gis2dCommand::OpenSource(open_source::OpenSource { feature_id: str_arg(&["featureId", "feature_id"]).unwrap_or_default() })),
            "proposeBoundsRegion" => Ok(Gis2dCommand::ProposeBoundsRegion(propose_bounds_region::ProposeBoundsRegion {})),
            "importMapFile" => Ok(Gis2dCommand::ImportMapFile(import_map_file::ImportMapFile {})),
            "exportMapFile" => Ok(Gis2dCommand::ExportMapFile(export_map_file::ExportMapFile { format: str_arg(&["format", "value"]).unwrap_or_else(|| "geojson".into()) })),
            "drawFeature" => Ok(Gis2dCommand::DrawFeature(draw_feature::DrawFeature {
                collection: str_arg(&["collection"]).unwrap_or_else(|| "positions".into()),
                coordinates: str_arg(&["coordinates"]).or_else(|| args.get("coordinates").map(ToString::to_string)).unwrap_or_default(),
                label: str_arg(&["label"]).unwrap_or_default(),
            })),
            "editVertex" => Ok(Gis2dCommand::EditVertex(edit_vertex::EditVertex {
                collection: str_arg(&["collection"]).unwrap_or_else(|| "routes".into()),
                feature_id: str_arg(&["featureId", "feature_id"]).unwrap_or_default(),
                operation: str_arg(&["operation"]).unwrap_or_else(|| "move".into()),
                ring: f64_arg(&["ring"]).filter(|ring| ring.fract() == 0.0 && (0.0..f64::from(u32::MAX)).contains(ring)).map_or(0, |ring| ring as u32),
                index: f64_arg(&["index"]).filter(|index| index.fract() == 0.0 && (0.0..f64::from(u32::MAX)).contains(index)).map_or(u32::MAX, |index| index as u32),
                lon: f64_arg(&["lon"]).unwrap_or_default(),
                lat: f64_arg(&["lat"]).unwrap_or_default(),
            })),
            "setFeatureStyle" => Ok(Gis2dCommand::SetFeatureStyle(set_feature_style::SetFeatureStyle {
                collection: str_arg(&["collection"]).unwrap_or_else(|| "positions".into()),
                feature_id: str_arg(&["featureId", "feature_id"]).unwrap_or_default(),
                key: str_arg(&["key"]).unwrap_or_default(),
                value: str_arg(&["value"]).or_else(|| f64_arg(&["value"]).map(|value| value.to_string())).unwrap_or_default(),
            })),
            "duplicateSelection" => Ok(Gis2dCommand::DuplicateSelection(duplicate_selection::DuplicateSelection {})),
            "bufferSelection" => Ok(Gis2dCommand::BufferSelection(buffer_selection::BufferSelection { distance: f64_arg(&["distance"]).unwrap_or(features::geometry_operations::DEFAULT_BUFFER_METRES) })),
            "simplifySelection" => Ok(Gis2dCommand::SimplifySelection(simplify_selection::SimplifySelection { tolerance: f64_arg(&["tolerance"]).unwrap_or(features::geometry_operations::DEFAULT_SIMPLIFY_METRES) })),
            "hullSelection" => Ok(Gis2dCommand::HullSelection(hull_selection::HullSelection {})),
            "centroidSelection" => Ok(Gis2dCommand::CentroidSelection(centroid_selection::CentroidSelection {})),
            "uniteSelection" => Ok(Gis2dCommand::UniteSelection(unite_selection::UniteSelection {})),
            "intersectSelection" => Ok(Gis2dCommand::IntersectSelection(intersect_selection::IntersectSelection {})),
            "subtractSelection" => Ok(Gis2dCommand::SubtractSelection(subtract_selection::SubtractSelection {})),
            "addFeatureProperty" => {
                let (key, value) = features::attribute_entry(str_arg(&["key"]), str_arg(&["value"]).unwrap_or_default());
                Ok(Gis2dCommand::AddFeatureProperty(add_feature_property::AddFeatureProperty {
                    collection: str_arg(&["collection"]).unwrap_or_else(|| "positions".into()),
                    feature_id: str_arg(&["featureId", "feature_id"]).unwrap_or_default(),
                    key,
                    kind: str_arg(&["kind"]).unwrap_or_default(),
                    value,
                }))
            }
            "removeFeatureProperty" => Ok(Gis2dCommand::RemoveFeatureProperty(remove_feature_property::RemoveFeatureProperty {
                collection: str_arg(&["collection"]).unwrap_or_else(|| "positions".into()),
                feature_id: str_arg(&["featureId", "feature_id"]).unwrap_or_default(),
                key: str_arg(&["key"]).unwrap_or_default(),
            })),
            "splitRoute" => Ok(Gis2dCommand::SplitRoute(split_route::SplitRoute {
                feature_id: str_arg(&["featureId", "feature_id"]).unwrap_or_default(),
                vertex: f64_arg(&["vertex"]).filter(|vertex| vertex.fract() == 0.0 && (0.0..f64::from(u32::MAX)).contains(vertex)).map_or(0, |vertex| vertex as u32),
                place: str_arg(&["place"]).unwrap_or_default(),
            })),
            "joinRoutes" => Ok(Gis2dCommand::JoinRoutes(join_routes::JoinRoutes {})),
            "toggleSnapping" => Ok(Gis2dCommand::ToggleSnapping(toggle_snapping::ToggleSnapping {})),
            "selectByAttribute" => Ok(Gis2dCommand::SelectByAttribute(select_by_attribute::SelectByAttribute {
                attribute: str_arg(&["attribute"]).unwrap_or_default(),
                operator: str_arg(&["operator"]).unwrap_or_else(|| "equals".into()),
                value: str_arg(&["value"]).or_else(|| f64_arg(&["value"]).map(|value| value.to_string())).unwrap_or_default(),
            })),
            "colourByAttribute" => Ok(Gis2dCommand::ColourByAttribute(colour_by_attribute::ColourByAttribute {
                attribute: str_arg(&["attribute"]).unwrap_or_default(),
                mode: str_arg(&["mode"]).unwrap_or_else(|| "categories".into()),
                classes: f64_arg(&["classes"]).map_or(5, |classes| if classes.fract() == 0.0 && (0.0..100.0).contains(&classes) { classes as u32 } else { 0 }),
            })),
            "resetSelectionStyle" => Ok(Gis2dCommand::ResetSelectionStyle(reset_selection_style::ResetSelectionStyle {})),
            "setTableView" => Ok(Gis2dCommand::SetTableView(set_table_view::SetTableView {
                field: str_arg(&["field"]).unwrap_or_default(),
                value: str_arg(&["value"]).unwrap_or_default(),
            })),
            "goTo" => Ok(Gis2dCommand::GoTo(go_to::GoTo { query: str_arg(&["query", "value"]).unwrap_or_default() })),
            "fitSelection" => Ok(Gis2dCommand::FitSelection(fit_selection::FitSelection { area: str_arg(&["area"]).unwrap_or_default() })),
            other => Err(Fault::from(format!(
                "action '{other}' is not a framework-reserved action (history/clipboard/revert/filter/noteShellCommand) — \
                 app actions are dispatched exclusively through the typed command channel now (see `dispatch_typed_command`)"
            ))),
        }
    }

    fn handle(
        command: &Gis2dCommand,
        doc: &ArtifactView<'_, GisMapSnapshot>,
        cfg: &ConfigView<'_, NoConfig>,
        interaction: &InteractionView<'_>,
        _view_state: Option<&semio_plugin::ViewModel>,
        _draft: &DraftView<'_, Self::Draft>,
        _engines: &EngineHandles,
    ) -> Result<Emit<GisMapMutation, NoConfigMutation, Self::DraftMutation>, Fault> {
        let selected = interaction.selection(GIS2D_INTERACTION_DOMAIN).ids.clone();
        let mut emit = match command {
            Gis2dCommand::DeleteSelection(_) => delete_features(doc.snapshot, &selected),
            Gis2dCommand::DuplicateSelection(_) => duplicate_features(doc.snapshot, &selected),
            Gis2dCommand::JoinRoutes(_) => join_selected_routes(doc.snapshot, &selected)?,
            Gis2dCommand::SplitRoute(payload) => split_route::apply(payload, doc.snapshot, &selected)?,
            Gis2dCommand::ImportMapFileContent(file) => transfer::import_emit(doc.snapshot, file, _view_state)?,
            Gis2dCommand::ColourByAttribute(payload) => colour_emit(payload, doc.snapshot, &selected)?,
            Gis2dCommand::ResetSelectionStyle(_) => reset_emit(doc.snapshot, &selected)?,
            command => match geometry_operation(command) {
                Some(operation) => features::geometry_operations::apply(doc.snapshot, operation, &selected)?,
                None => command.dispatch(doc, cfg)?,
            },
        };
        gis2d_selection_notice(command, &mut emit, _view_state);
        if let Some(view) = _view_state {
            let config = map_config::current(cfg);
            if let Some(mutation) = gis2d_map_window_mutation(command, doc.snapshot, &config, &selected) {
                emit.window_config_mutations.push(map_config::addressed(view, mutation)?);
            }
        }
        Ok(emit)
    }

    /// 🕹️ Interaction-less twin of [`Self::render_with_request_context`] (exports, tests, the
    /// framework's own default body): one render implementation against an empty domain.
    fn render(body_key: &str, doc: &ArtifactView<'_, GisMapSnapshot>, cfg: &ConfigView<'_, NoConfig>, view_state: &semio_plugin::ViewModel) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {
        Self::render_body(body_key, doc, cfg, view_state, &Gis2dInteractionSnapshot::default())
    }

    /// 🕹️ Resolves the live [`GIS2D_INTERACTION_DOMAIN`] (selection + `"pointer"` hover) once per
    /// render and threads it into the map window, so a `TiledMapHost` feature pick round-trips back
    /// as a highlighted feature and a hover popup instead of dying in the framework's store.
    fn render_with_request_context(
        _owner: &semio_plugin::ArtifactInstanceOperationOwnerHandle,
        body_key: &str,
        doc: &ArtifactView<'_, GisMapSnapshot>,
        cfg: &ConfigView<'_, NoConfig>,
        view_state: &semio_plugin::ViewModel,
        _transient: &semio_plugin::TransientView<'_, Self::Transient>,
        interaction: &InteractionView<'_>,
        cx:&mut semio_plugin::StepContext<'_>,
    ) -> semio_plugin::OriginalRenderResult<semio_plugin::ComponentTree> {
        let rendered:semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree>=(||{
        Self::render_body(body_key, doc, cfg, view_state, &Gis2dInteractionSnapshot::from_interaction(interaction))

        })();
        rendered.map(Some).map_err(Into::into)
        }

    fn window_measures(doc: &ArtifactView<'_, GisMapSnapshot>, cfg: &ConfigView<'_, NoConfig>, view_state: &semio_plugin::ViewModel) -> HashMap<String, Vec<WindowMeasure>> {
        let config = &map_config::current(cfg);
        HashMap::from([(map::GIS2D_PLAY_WINDOW_MAIN.into(), map::window_measures(doc.snapshot, config, view_state))])
    }

    /// 🖱️ Interaction-less twin of [`Self::context_menu_with_request_context`] — an empty `"features"`
    /// domain, so `clearSelection` renders disabled.
    fn context_menu(
        request: &semio_plugin::ContextMenuRequest,
        doc: &ArtifactView<'_, GisMapSnapshot>,
        _cfg: &ConfigView<'_, NoConfig>,
        view_state: &semio_plugin::ViewModel,
        registry: &semio_plugin::AppActionRegistry,
    ) -> Vec<semio_plugin::ContextMenuItemSpec> {
        ::semio_framework_async::poll::resolve_ready(async { gis2d_context_menu_items(registry, view_state, request.surface.as_ref(), &[], doc.snapshot).await })
    }

    /// 🕹️ `clearSelection` is gated on the AUTHORITATIVE framework-owned `"features"` selection, not on
    /// `ContextMenuRequest.surface.selection` — a layer picked in the document tree never reaches the
    /// map surface's own painted ids, so the surface field alone would leave the row permanently
    /// disabled (ticket 26/08/14/FIRST-CLASS-HOVER-AND-SELECTION-MECHANISM).
    fn context_menu_with_request_context(
        request: &semio_plugin::ContextMenuRequest,
        doc: &ArtifactView<'_, GisMapSnapshot>,
        _cfg: &ConfigView<'_, NoConfig>,
        view_state: &semio_plugin::ViewModel,
        interaction: &InteractionView<'_>,
        registry: &semio_plugin::AppActionRegistry,
    ) -> Vec<semio_plugin::ContextMenuItemSpec> {
        let selected = Gis2dInteractionSnapshot::from_interaction(interaction).ids;
        ::semio_framework_async::poll::resolve_ready(async { gis2d_context_menu_items(registry, view_state, request.surface.as_ref(), &selected, doc.snapshot).await })
    }
}
//#endregion 🔖️Gis2dPlayApp
