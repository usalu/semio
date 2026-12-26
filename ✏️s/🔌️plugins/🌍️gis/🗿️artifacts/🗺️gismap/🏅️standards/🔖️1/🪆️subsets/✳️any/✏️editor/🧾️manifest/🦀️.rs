//! 🧾️ Manifest of the GIS 2D play app: the layer argument options and the app definition that stitches every command, panel and window. See [`super`].

use crate::editor::gis2d::commands::{example, features, inference, transfer, view};
use crate::editor::gis2d::modes::edit;
use crate::editor::gis2d::constants_and_io::{gis2d_features_in_port, gis2d_io, gis2d_map_out_port, GIS2D_DEFAULT_FEATURE_SPAN, GIS_MAP_LAYER_IDS};
use crate::editor::gis2d::modes::edit::windows::map;
use crate::editor::gis2d::panels::{artifact as document_panel, catalogue as catalogue_panel, inspection as inspection_panel};
use crate::standards::v1::subsets::any::artifact_declaration::artifact_kind;
use semio_framework::InteractiveJobClassification;
use semio_plugin::ActionArgDef;
use semio_plugin::ActionArgOption;
use semio_plugin::ActionDefinition;
use semio_plugin::ActionKind;
use semio_plugin::CommandDefinition;
use semio_plugin::Editor;
use semio_plugin::GranularityDefinition;
use semio_plugin::HierarchyProvider;
use semio_plugin::HoverSpec;
use semio_plugin::InteractionDefinition;
use semio_plugin::InteractionRef;
use semio_ui_locale::Label;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::MergeMode;
use semio_plugin::SelectionMethod;
use semio_plugin::SelectionMode;
use semio_plugin::SelectionSpec;
use semio_plugin::UtilityDefinition;

//#region 🔖️Manifest
/// 🗣️ The manifest-time localized names of [`GIS_MAP_LAYER_IDS`], in the same order — the static twin
/// of the runtime `gis2d_layer_label`, because `ActionArgOption` is built once at manifest time and
/// cannot reach the view state's resolved label set. `gis2d_layer_arg_options_cover_every_layer` pins
/// the two tables together.
pub const GIS_MAP_LAYER_ARG_NAMES: &[(&str, &str)] = &[
    ("Raster", "Raster"),
    ("Water", "Wasser"),
    ("Land", "Land"),
    ("Roads", "Straßen"),
    ("Buildings", "Gebäude"),
    ("Borders", "Grenzen"),
    ("Labels", "Beschriftungen"),
    ("Positions", "Positionen"),
    ("Position Labels", "Positionsbeschriftungen"),
    ("Routes", "Routen"),
    ("Regions", "Regionen"),
];

/// 🗂️ The staged map-layer choice shared by `toggleLayerVisibility` and `setLayerStrokeScale`.
fn gis2d_layer_arg() -> ActionArgDef {
    let options = GIS_MAP_LAYER_IDS.iter().zip(GIS_MAP_LAYER_ARG_NAMES).map(|((id, _, _), (english, german))| ActionArgOption::new(*id, LocalizedLabel::native(*english, *german))).collect();
    ActionArgDef::select("layerId", LocalizedLabel::native("Layer", "Ebene"), options).default_value(&"positions")
}

/// 🎭️ The staged document-collection choice every per-feature editing verb takes.
fn gis2d_collection_arg() -> ActionArgDef {
    let options = features::GIS_MAP_FEATURE_COLLECTIONS.iter().map(|(id, english, german, _)| ActionArgOption::new(*id, LocalizedLabel::native(*english, *german))).collect();
    ActionArgDef::select("collection", LocalizedLabel::native("Collection", "Sammlung"), options).default_value(&"positions")
}

/// 🎯️ The staged feature address — empty addresses the collection's newest entry for `moveFeature`/`renameFeature`/
/// `setFeatureProperty`, so the rail can dispatch them right after an `addFeature`; `deleteFeature` requires a named feature.
fn gis2d_feature_id_arg() -> ActionArgDef {
    ActionArgDef::text("featureId", LocalizedLabel::native("Feature", "Objekt")).default_value(&"")
}

/// 🪛️ One map tool of [`map::UTILITIES`]: every tool keeps commands usable while active and all but the selection tools show a crosshair.
fn gis2d_utility((id, english, german, icon, keys): (&str, &str, &str, &str, &str)) -> UtilityDefinition {
    let mut utility = UtilityDefinition::new(id, LocalizedLabel::native(english, german), icon);
    utility.keys = Some(keys.into());
    utility.allows_actions_while_active = true;
    utility.cursor = (!id.starts_with("select")).then(|| "crosshair".into());
    utility
}

pub fn create_gis2d_app() -> semio_plugin::AppDefinition {
    Editor::builder(crate::GISMAP_DIALECT).document(["semio", "gis", "2d"])
            .terminology("reuse")
            .terminology_document("reuse", [LocalizedLabel::native("Designing with Existing Stock", "Entwerfen mit Bestand"), LocalizedLabel::native("Trace", "Verfolgen")])
            .artifact_kind(artifact_kind())
            .media_input(gis2d_features_in_port())
            .media_output(gis2d_map_out_port())
            .icon_id("gis2d")
            .mode_def(edit::definition())
            .default_mode_id(edit::GIS2D_PLAY_MODE_EDIT)
            .window_kind_def(map::definition())
            .default_layout(edit::layout())
            .panel_tab_def(document_panel::definition())
            .panel_tab_def(catalogue_panel::definition())
            .panel_tab_def(inspection_panel::definition())
            .interaction(InteractionDefinition {
                id: "features".into(),
                label: LocalizedLabel::native("Features", "Objekte"),
                granularities: vec![
                    GranularityDefinition { id: "layer".into(), label: LocalizedLabel::native("Layer", "Ebene"), icon_id: "layers".into() },
                    GranularityDefinition { id: "feature".into(), label: LocalizedLabel::native("Feature", "Objekt"), icon_id: "crosshair".into() },
                ],
                hierarchy: HierarchyProvider::Flat,
                hover: HoverSpec::default(),
                selection: SelectionSpec {
                    modes: vec![SelectionMode::Multiple, SelectionMode::Single],
                    methods: vec![SelectionMethod::Pick, SelectionMethod::Rectangle, SelectionMethod::Lasso],
                    merges: vec![MergeMode::Replace, MergeMode::Additive, MergeMode::Subtractive, MergeMode::Invertive],
                    transitive: false,
                    broadcast: true,
                },
            })
            .window_kind_interactions(map::GIS2D_PLAY_WINDOW_MAIN, vec![InteractionRef::new("features")])
            .utility(gis2d_utility(map::UTILITIES[0]))
            .utility(gis2d_utility(map::UTILITIES[1]))
            .utility(gis2d_utility(map::UTILITIES[2]))
            .utility(gis2d_utility(map::UTILITIES[3]))
            .utility(gis2d_utility(map::UTILITIES[4]))
            .utility(gis2d_utility(map::UTILITIES[5]))
            .utility(gis2d_utility(map::UTILITIES[6]))
            .window_kind_utilities(map::GIS2D_PLAY_WINDOW_MAIN, map::UTILITIES.iter().map(|utility| utility.0.into()).collect())
            .command(CommandDefinition::new("setActiveExample", LocalizedLabel::native("Set Active Example", "Aktives Beispiel festlegen"), "document", "panel-left", ActionKind::Mutation))
            .action_destructive("setActiveExample")
            .command(CommandDefinition::new("patchPositions", LocalizedLabel::native("Patch Positions", "Positionen aktualisieren"), "document", "map-pin", ActionKind::Mutation))
            .command(CommandDefinition::new("patchRoutes", LocalizedLabel::native("Patch Routes", "Routen aktualisieren"), "document", "waypoints", ActionKind::Mutation))
            .command(CommandDefinition::new("patchRoute", LocalizedLabel::native("Patch Route", "Route aktualisieren"), "document", "waypoints", ActionKind::Mutation))
            .command(CommandDefinition::new("addFeature", LocalizedLabel::native("Add Feature", "Objekt hinzufügen"), "document", "plus", ActionKind::Mutation))
            .command(CommandDefinition::new("moveFeature", LocalizedLabel::native("Move Feature", "Objekt verschieben"), "document", "move", ActionKind::Mutation))
            .command(CommandDefinition::new("renameFeature", LocalizedLabel::native("Rename Feature", "Objekt umbenennen"), "document", "pencil", ActionKind::Mutation))
            .command(CommandDefinition::new("setFeatureProperty", LocalizedLabel::native("Set Feature Property", "Objekteigenschaft setzen"), "document", "tag", ActionKind::Mutation))
            .command(CommandDefinition::new("deleteFeature", LocalizedLabel::native("Delete Feature", "Objekt löschen"), "document", "trash-2", ActionKind::Mutation))
            .action_destructive("deleteFeature")
            .command(CommandDefinition::new("deleteSelection", LocalizedLabel::native("Delete Selection", "Auswahl löschen"), "document", "trash-2", ActionKind::Mutation))
            .action_destructive("deleteSelection")
            .command(CommandDefinition::new("drawFeature", LocalizedLabel::native("Draw Feature", "Objekt zeichnen"), "document", "pen-tool", ActionKind::Mutation))
            .command(CommandDefinition::new("editVertex", LocalizedLabel::native("Edit Vertex", "Stützpunkt bearbeiten"), "document", "spline", ActionKind::Mutation))
            .command(CommandDefinition::new("setFeatureStyle", LocalizedLabel::native("Set Feature Style", "Objektstil festlegen"), "document", "palette", ActionKind::Mutation))
            .command(CommandDefinition::new("duplicateSelection", LocalizedLabel::native("Duplicate Selection", "Auswahl duplizieren"), "document", "copy", ActionKind::Mutation))
            .command(CommandDefinition::new("addFeatureProperty", LocalizedLabel::native("Add Attribute", "Attribut hinzufügen"), "document", "tags", ActionKind::Mutation))
            .command(CommandDefinition::new("removeFeatureProperty", LocalizedLabel::native("Remove Attribute", "Attribut entfernen"), "document", "minus", ActionKind::Mutation))
            .command(CommandDefinition::new("splitRoute", LocalizedLabel::native("Split Route", "Route teilen"), "document", "scissors", ActionKind::Mutation))
            .command(CommandDefinition::new("joinRoutes", LocalizedLabel::native("Join Routes", "Routen verbinden"), "document", "git-merge", ActionKind::Mutation))
            .command(CommandDefinition::new(transfer::IMPORT_ACTION, LocalizedLabel::native("Import Map File…", "Kartendatei importieren…"), "transfer", "import", ActionKind::Shell))
            .command(CommandDefinition::new(transfer::EXPORT_ACTION, LocalizedLabel::native("Export Map File", "Kartendatei exportieren"), "transfer", "export", ActionKind::Shell))
            .command(CommandDefinition { in_palette: false, ..CommandDefinition::bounded_catalog(transfer::FILE_ACTION, LocalizedLabel::native("Load Map File", "Kartendatei laden"), "transfer", ActionKind::Mutation) })
            .action_with(ActionDefinition::new("toggleLayerVisibility", LocalizedLabel::native("Toggle Layer Visibility", "Ebenensichtbarkeit umschalten"), ActionKind::View, "eye"))
            .action_with(ActionDefinition { category: Some("view".into()), ..ActionDefinition::new("fitWorld", LocalizedLabel::native("Fit World", "Welt einpassen"), ActionKind::View, "maximize-2") })
            .action_with(ActionDefinition::new("setCamera", LocalizedLabel::native("Set Camera", "Kamera festlegen"), ActionKind::View, "camera"))
            .action_with(ActionDefinition::new("setRenderMode", LocalizedLabel::native("Set Render Mode", "Darstellungsmodus festlegen"), ActionKind::View, "image"))
            .action_with(ActionDefinition::new("setVectorStyle", LocalizedLabel::native("Set Vector Style", "Vektorstil festlegen"), ActionKind::View, "paintbrush"))
            .action_with(ActionDefinition::new("toggleSnapping", LocalizedLabel::native("Toggle Snapping", "Einrasten umschalten"), ActionKind::View, "magnet"))
            .action_with(ActionDefinition::new("setLodMode", LocalizedLabel::native("Set LOD Mode", "LOD-Modus festlegen"), ActionKind::View, "layers"))
            .action_with(ActionDefinition { category: Some("view".into()), ..ActionDefinition::new("focusFeature", LocalizedLabel::native("Focus Feature", "Objekt fokussieren"), ActionKind::View, "target") })
            .action_with(ActionDefinition::new("goTo", LocalizedLabel::native("Go To", "Gehe zu"), ActionKind::View, "crosshair"))
            .action_with(ActionDefinition { category: Some("view".into()), ..ActionDefinition::new("fitSelection", LocalizedLabel::native("Fit Selection", "Auswahl einpassen"), ActionKind::View, "scan") })
            .action_with(ActionDefinition::new("moveLayer", LocalizedLabel::native("Move Layer", "Ebene verschieben"), ActionKind::View, "layers"))
            .action_with(ActionDefinition::new("setLayerStrokeScale", LocalizedLabel::native("Set Layer Stroke Scale", "Ebenenstrichstärke festlegen"), ActionKind::View, "sliders-horizontal"))
            .action_with(ActionDefinition { category: Some("open".into()), ..ActionDefinition::new("openSource", LocalizedLabel::native("Open Source", "Quelle öffnen"), ActionKind::Shell, "hard-drive") })
            .command(CommandDefinition::new("proposeBoundsRegion", LocalizedLabel::native("Propose Bounds Region", "Begrenzungsregion vorschlagen"), "inference", "square-dashed", ActionKind::Shell))
            .action_interactive_job("setActiveExample", InteractiveJobClassification::Migrated)
            .action_interactive_job("patchPositions", InteractiveJobClassification::Migrated)
            .action_interactive_job("patchRoutes", InteractiveJobClassification::Migrated)
            .action_interactive_job("patchRoute", InteractiveJobClassification::Migrated)
            .action_interactive_job("addFeature", InteractiveJobClassification::Migrated)
            .action_interactive_job("moveFeature", InteractiveJobClassification::Migrated)
            .action_interactive_job("renameFeature", InteractiveJobClassification::Migrated)
            .action_interactive_job("setFeatureProperty", InteractiveJobClassification::Migrated)
            .action_interactive_job("deleteFeature", InteractiveJobClassification::Migrated)
            .action_interactive_job("deleteSelection", InteractiveJobClassification::Migrated)
            .action_interactive_job("toggleLayerVisibility", InteractiveJobClassification::Migrated)
            .action_interactive_job("fitWorld", InteractiveJobClassification::Migrated)
            .action_interactive_job("setCamera", InteractiveJobClassification::Migrated)
            .action_interactive_job("setRenderMode", InteractiveJobClassification::Migrated)
            .action_interactive_job("setVectorStyle", InteractiveJobClassification::Migrated)
            .action_interactive_job("setLodMode", InteractiveJobClassification::Migrated)
            .action_interactive_job("focusFeature", InteractiveJobClassification::Migrated)
            .action_interactive_job("moveLayer", InteractiveJobClassification::Migrated)
            .action_interactive_job("setLayerStrokeScale", InteractiveJobClassification::Migrated)
            .action_interactive_job("openSource", InteractiveJobClassification::Migrated)
            .action_interactive_job("proposeBoundsRegion", InteractiveJobClassification::Migrated)
            .action_interactive_job(transfer::IMPORT_ACTION, InteractiveJobClassification::Migrated)
            .action_interactive_job(transfer::FILE_ACTION, InteractiveJobClassification::Migrated)
            .action_interactive_job(transfer::EXPORT_ACTION, InteractiveJobClassification::Migrated)
            .action_interactive_job("drawFeature", InteractiveJobClassification::Migrated)
            .action_interactive_job("editVertex", InteractiveJobClassification::Migrated)
            .action_interactive_job("setFeatureStyle", InteractiveJobClassification::Migrated)
            .action_interactive_job("duplicateSelection", InteractiveJobClassification::Migrated)
            .action_interactive_job("goTo", InteractiveJobClassification::Migrated)
            .action_interactive_job("fitSelection", InteractiveJobClassification::Migrated)
            .action_interactive_job("addFeatureProperty", InteractiveJobClassification::Migrated)
            .action_interactive_job("removeFeatureProperty", InteractiveJobClassification::Migrated)
            .action_interactive_job("splitRoute", InteractiveJobClassification::Migrated)
            .action_interactive_job("joinRoutes", InteractiveJobClassification::Migrated)
            .action_interactive_job("toggleSnapping", InteractiveJobClassification::Migrated)
            .command_args("drawFeature", vec![
                gis2d_collection_arg(),
                ActionArgDef::text("coordinates", LocalizedLabel::native("Coordinates", "Koordinaten")).describe(LocalizedLabel::native("JSON list of [longitude, latitude] pairs.", "JSON-Liste von [Länge, Breite]-Paaren.")).required(),
                ActionArgDef::text("label", LocalizedLabel::native("Label", "Bezeichnung")).default_value(&""),
            ])
            .command_args("editVertex", vec![
                ActionArgDef::select("collection", LocalizedLabel::native("Collection", "Sammlung"), vec![
                    ActionArgOption::new("routes", LocalizedLabel::native("Routes", "Routen")),
                    ActionArgOption::new("regions", LocalizedLabel::native("Regions", "Regionen")),
                ]).default_value(&"routes"),
                gis2d_feature_id_arg(),
                ActionArgDef::select("operation", LocalizedLabel::native("Operation", "Vorgang"), vec![
                    ActionArgOption::new("move", LocalizedLabel::native("Move", "Verschieben")),
                    ActionArgOption::new("insert", LocalizedLabel::native("Insert", "Einfügen")),
                    ActionArgOption::new("delete", LocalizedLabel::native("Delete", "Löschen")),
                ]).default_value(&"move"),
                ActionArgDef::number("index", LocalizedLabel::native("Vertex", "Stützpunkt")).default_value(&0.0),
                ActionArgDef::number("lon", LocalizedLabel::native("Longitude", "Längengrad")).default_value(&0.0),
                ActionArgDef::number("lat", LocalizedLabel::native("Latitude", "Breitengrad")).default_value(&0.0),
            ])
            .command_args("setFeatureStyle", vec![
                gis2d_collection_arg(),
                gis2d_feature_id_arg(),
                ActionArgDef::select("key", LocalizedLabel::native("Style", "Stil"), vec![
                    ActionArgOption::new("color", LocalizedLabel::native("Colour", "Farbe")),
                    ActionArgOption::new("width", LocalizedLabel::native("Width", "Breite")),
                    ActionArgOption::new("opacity", LocalizedLabel::native("Opacity", "Deckkraft")),
                ]).default_value(&"color"),
                ActionArgDef::text("value", LocalizedLabel::native("New Value", "Neuer Wert")).default_value(&""),
            ])
            .action_args("fitSelection", vec![ActionArgDef::text("area", LocalizedLabel::native("Area", "Bereich")).describe(LocalizedLabel::native("West, south, east and north in degrees; empty frames the selection.", "West, Süd, Ost und Nord in Grad; leer passt die Auswahl ein.")).default_value(&"").hidden()])
            .action_args("goTo", vec![ActionArgDef::text("query", LocalizedLabel::native("Place", "Ort")).describe(LocalizedLabel::native("Label or id of a feature, whole or in part, or latitude, longitude.", "Bezeichnung oder Id eines Objekts, ganz oder teilweise, oder Breite, Länge.")).required()])
            .command_args(transfer::EXPORT_ACTION, vec![
                ActionArgDef::select("format", LocalizedLabel::native("Format", "Format"), transfer::targets().map(|target| ActionArgOption::new(target.id, LocalizedLabel::native(target.label, target.label))).collect()).default_value(&"geojson"),
            ])
            .command_args(transfer::FILE_ACTION, vec![
                ActionArgDef::text("name", LocalizedLabel::native("File Name", "Dateiname")).describe(LocalizedLabel::native("Name of the file; its extension selects the format.", "Name der Datei; die Endung bestimmt das Format.")).required().hidden(),
                ActionArgDef::text("payload", LocalizedLabel::native("File Content", "Dateiinhalt")).describe(LocalizedLabel::native("Complete text of the map file.", "Vollständiger Text der Kartendatei.")).required().hidden(),
            ].into_iter().chain(transfer::file_drop_arguments()).collect::<Vec<_>>())
            .action_describe(transfer::IMPORT_ACTION, LocalizedLabel::native("Adds the features of a GeoJSON, GPX, KML or CSV file of at most 256 KB, 1,000 features and 512 KB of feature data to the map as one undoable step. Ids already in use are renamed.", "Fügt der Karte die Objekte einer GeoJSON-, GPX-, KML- oder CSV-Datei mit höchstens 256 KB, 1.000 Objekten und 512 KB Objektdaten als einen widerrufbaren Schritt hinzu. Bereits vergebene Ids werden umbenannt."))
            .action_describe(transfer::FILE_ACTION, LocalizedLabel::native("Adds the features of a selected map file to the map.", "Fügt der Karte die Objekte einer ausgewählten Kartendatei hinzu."))
            .action_describe(transfer::EXPORT_ACTION, LocalizedLabel::native("Downloads the map as GeoJSON, GPX, KML or CSV, or as an SVG, PNG, PDF or DWG drawing of at most 1 MB. GPX keeps areas as closed tracks, has no feature ids and keeps only name, comment, description, symbol and kind.", "Lädt die Karte als GeoJSON, GPX, KML oder CSV oder als SVG-, PNG-, PDF- oder DWG-Zeichnung mit höchstens 1 MB herunter. GPX hält Flächen als geschlossene Tracks, kennt keine Objekt-Ids und behält nur Name, Kommentar, Beschreibung, Symbol und Art."))
            .command_args("setActiveExample", vec![
                ActionArgDef::select("exampleId", LocalizedLabel::native("Example", "Beispiel"), example::example_arg_options()).default_value(&example::DEFAULT_EXAMPLE_ID),
            ])
            .command_args("addFeature", vec![
                gis2d_collection_arg(),
                ActionArgDef::text("label", LocalizedLabel::native("Label", "Bezeichnung")).default_value(&""),
                ActionArgDef::number("lon", LocalizedLabel::native("Longitude", "Längengrad")).default_value(&0.0),
                ActionArgDef::number("lat", LocalizedLabel::native("Latitude", "Breitengrad")).default_value(&0.0),
                ActionArgDef::number("span", LocalizedLabel::native("Span", "Ausdehnung")).default_value(&GIS2D_DEFAULT_FEATURE_SPAN),
            ])
            .command_args("moveFeature", vec![
                gis2d_collection_arg(),
                gis2d_feature_id_arg(),
                ActionArgDef::number("lon", LocalizedLabel::native("Longitude", "Längengrad")).default_value(&0.0),
                ActionArgDef::number("lat", LocalizedLabel::native("Latitude", "Breitengrad")).default_value(&0.0),
            ])
            .command_args("renameFeature", vec![
                gis2d_collection_arg(),
                gis2d_feature_id_arg(),
                ActionArgDef::text("label", LocalizedLabel::native("Label", "Bezeichnung")).default_value(&""),
            ])
            .command_args("setFeatureProperty", vec![
                gis2d_collection_arg(),
                gis2d_feature_id_arg(),
                ActionArgDef::text("key", LocalizedLabel::native("Property", "Eigenschaft")).default_value(&""),
                ActionArgDef::text("value", LocalizedLabel::native("New Value", "Neuer Wert")).default_value(&""),
            ])
            .command_args("addFeatureProperty", vec![
                gis2d_collection_arg(),
                gis2d_feature_id_arg(),
                ActionArgDef::text("key", LocalizedLabel::native("Attribute", "Attribut")).default_value(&""),
                ActionArgDef::select("kind", LocalizedLabel::native("Kind", "Art"), vec![
                    ActionArgOption::new("text", LocalizedLabel::native("Text", "Text")),
                    ActionArgOption::new("number", LocalizedLabel::native("Number", "Zahl")),
                    ActionArgOption::new("boolean", LocalizedLabel::native("Yes/No", "Ja/Nein")),
                ]).default_value(&"text"),
                ActionArgDef::text("value", LocalizedLabel::native("Value", "Wert")).default_value(&""),
            ])
            .command_args("removeFeatureProperty", vec![
                gis2d_collection_arg(),
                gis2d_feature_id_arg(),
                ActionArgDef::text("key", LocalizedLabel::native("Attribute", "Attribut")).default_value(&""),
            ])
            .command_args("splitRoute", vec![
                gis2d_feature_id_arg(),
                ActionArgDef::number("vertex", LocalizedLabel::native("Vertex Number", "Stützpunktnummer")).describe(LocalizedLabel::native("Counted from 1, between the two ends of the route.", "Ab 1 gezählt, zwischen den beiden Enden der Route.")).default_value(&2.0),
                ActionArgDef::text("place", LocalizedLabel::native("Place", "Ort")).default_value(&"").hidden(),
            ])
            .command_args("deleteFeature", vec![gis2d_collection_arg(), gis2d_feature_id_arg()])
            .action_args("toggleLayerVisibility", vec![gis2d_layer_arg()])
            .action_args("moveLayer", vec![
                ActionArgDef::select("layerId", LocalizedLabel::native("Layer", "Ebene"), GIS_MAP_LAYER_IDS.iter().zip(GIS_MAP_LAYER_ARG_NAMES).filter(|((id, _, _), _)| ["positions", "routes", "regions"].contains(id)).map(|((id, _, _), (english, german))| ActionArgOption::new(*id, LocalizedLabel::native(*english, *german))).collect()).default_value(&"positions").required(),
                ActionArgDef::select("direction", LocalizedLabel::native("Direction", "Richtung"), vec![ActionArgOption::new("up", LocalizedLabel::native("Up", "Nach oben")), ActionArgOption::new("down", LocalizedLabel::native("Down", "Nach unten"))]).default_value(&"up").required(),
            ])
            .action_args("setLayerStrokeScale", vec![
                gis2d_layer_arg(),
                ActionArgDef::slider("value", LocalizedLabel::native("Stroke Scale", "Strichstärke"), 0.25, 4.0).default_value(&1.0),
            ])
            .action_args("setRenderMode", vec![
                ActionArgDef::select("value", LocalizedLabel::native("Render Mode", "Darstellungsmodus"), vec![
                    ActionArgOption::new("image", LocalizedLabel::native("Image", "Bild")),
                    ActionArgOption::new("vector", LocalizedLabel::native("Vector", "Vektor")),
                    ActionArgOption::new("combined", LocalizedLabel::native("Combined", "Kombiniert")),
                ]).default_value(&"combined"),
            ])
            .action_args("setVectorStyle", vec![
                ActionArgDef::select("value", LocalizedLabel::native("Vector Style", "Vektorstil"), vec![
                    ActionArgOption::new("colored", LocalizedLabel::native("Colored", "Farbig")),
                    ActionArgOption::new("figureGround", LocalizedLabel::native("Figure Ground", "Figur-Grund")),
                    ActionArgOption::new("invertedFigure", LocalizedLabel::native("Inverted Figure", "Invertierte Figur")),
                ]).default_value(&"colored"),
            ])
            .action_args("setLodMode", vec![
                ActionArgDef::select("value", LocalizedLabel::native("LOD Mode", "LOD-Modus"), map::options::lod_mode::lod_arg_options()).default_value(&semio_framework_surface::tiled_map::MAP_LOD_MODE_AUTOMATIC),
            ])
            .keybinding("delete,backspace", "deleteSelection")
            .keybinding("mod+d", "duplicateSelection")
            .keybinding("mod+z", "undo")
            .keybinding("mod+shift+z", "redo")
            .io(gis2d_io())
            .interactive_jobs(InteractiveJobClassification::Migrated)
            .action_args("openSource", vec![ActionArgDef::text("featureId", LocalizedLabel::native("Feature", "Objekt")).describe(LocalizedLabel::native("Id of the map feature whose source to open.", "Id des Kartenobjekts, dessen Quelle geöffnet wird.")).required().hidden()])
            .command_args("patchPositions", vec![ActionArgDef::text("positionsJson", LocalizedLabel::native("Positions", "Positionen")).describe(LocalizedLabel::native("JSON list of features with their new coordinates.", "JSON-Liste der Objekte mit ihren neuen Koordinaten.")).required().hidden()])
            .command_args("patchRoute", vec![ActionArgDef::text("routeId", LocalizedLabel::native("Route", "Route")).required().hidden(), ActionArgDef::text("field", LocalizedLabel::native("Field", "Feld")).required().hidden(), ActionArgDef::text("value", LocalizedLabel::native("New Value", "Neuer Wert")).required().hidden()])
            .command_args("patchRoutes", vec![ActionArgDef::text_list("routeIds", LocalizedLabel::native("Routes", "Routen")).required().hidden(), ActionArgDef::text("field", LocalizedLabel::native("Field", "Feld")).required().hidden(), ActionArgDef::text("value", LocalizedLabel::native("New Value", "Neuer Wert")).required().hidden()])
            .action_describe("setActiveExample", LocalizedLabel::native("Replaces the whole map with one of the plugin's bundled map examples, by example id.", "Ersetzt die gesamte Karte durch eines der mitgelieferten Kartenbeispiele, anhand der Beispiel-Id."))
            .action_describe("patchPositions", LocalizedLabel::native("Replaces the coordinates of the map's features from a JSON position list, writing only the positions that change.", "Ersetzt die Koordinaten der Kartenobjekte aus einer JSON-Positionsliste und schreibt nur die sich ändernden Positionen."))
            .action_describe("patchRoutes", LocalizedLabel::native("Sets one named field (such as name or colour) on several routes at once.", "Setzt ein benanntes Feld (etwa Name oder Farbe) auf mehreren Routen gleichzeitig."))
            .action_describe("patchRoute", LocalizedLabel::native("Sets one named field of one route, such as its name, colour or waypoints.", "Setzt ein benanntes Feld einer Route, etwa Name, Farbe oder Wegpunkte."))
            .action_describe("addFeature", LocalizedLabel::native("Adds a new point, line or area feature with a label at longitude and latitude to a collection of the map.", "Fügt einer Sammlung der Karte ein neues Punkt-, Linien- oder Flächenobjekt mit Bezeichnung an Länge und Breite hinzu."))
            .action_describe("moveFeature", LocalizedLabel::native("Moves one map feature of a collection to new longitude and latitude.", "Verschiebt ein Kartenobjekt einer Sammlung an neue Länge und Breite."))
            .action_describe("renameFeature", LocalizedLabel::native("Renames one map feature of a collection.", "Benennt ein Kartenobjekt einer Sammlung um."))
            .action_describe("setFeatureProperty", LocalizedLabel::native("Changes one existing text, number or yes/no property of a map feature.", "Ändert eine vorhandene Text-, Zahlen- oder Ja/Nein-Eigenschaft eines Kartenobjekts."))
            .action_describe("deleteFeature", LocalizedLabel::native("Removes one feature by id from a collection of the map.", "Entfernt ein Objekt anhand seiner Id aus einer Sammlung der Karte."))
            .action_describe("deleteSelection", LocalizedLabel::native("Removes every selected map feature as one undoable step.", "Entfernt alle ausgewählten Kartenobjekte als einen widerrufbaren Schritt."))
            .action_describe("drawFeature", LocalizedLabel::native("Adds a point, line or area with exactly the given vertices to a collection of the map.", "Fügt einer Sammlung der Karte einen Punkt, eine Linie oder eine Fläche mit genau den angegebenen Stützpunkten hinzu."))
            .action_describe("editVertex", LocalizedLabel::native("Moves, inserts or deletes one vertex of a route or region.", "Verschiebt, ergänzt oder löscht einen Stützpunkt einer Route oder Region."))
            .action_describe("setFeatureStyle", LocalizedLabel::native("Sets or removes the colour, width or opacity of one map feature.", "Setzt oder entfernt Farbe, Breite oder Deckkraft eines Kartenobjekts."))
            .action_describe("duplicateSelection", LocalizedLabel::native("Copies every selected map feature, slightly offset, as one undoable step.", "Kopiert alle ausgewählten Kartenobjekte leicht versetzt als einen widerrufbaren Schritt."))
            .action_describe("addFeatureProperty", LocalizedLabel::native("Adds a new text, number or yes/no attribute to a map feature.", "Fügt einem Kartenobjekt ein neues Text-, Zahlen- oder Ja/Nein-Attribut hinzu."))
            .action_describe("removeFeatureProperty", LocalizedLabel::native("Removes one attribute of a map feature.", "Entfernt ein Attribut eines Kartenobjekts."))
            .action_describe("splitRoute", LocalizedLabel::native("Splits a route in two at a vertex between its ends; both keep its attributes and style.", "Teilt eine Route an einem Stützpunkt zwischen ihren Enden; beide behalten ihre Attribute und ihren Stil."))
            .action_describe("joinRoutes", LocalizedLabel::native("Joins two selected routes at their nearest ends, keeping the first one's attributes and style.", "Verbindet zwei ausgewählte Routen an ihren nächsten Enden; Attribute und Stil der ersten bleiben."))
            .action_describe("toggleSnapping", LocalizedLabel::native("Switches snapping of drawn and dragged vertices to nearby vertices on or off in this map window.", "Schaltet in diesem Kartenfenster das Einrasten gezeichneter und gezogener Stützpunkte an nahen Stützpunkten ein oder aus."))
            .action_describe("goTo", LocalizedLabel::native("Moves the camera to a feature by label or id, or to \"latitude, longitude\".", "Bewegt die Kamera zu einem Objekt nach Bezeichnung oder Id oder zu „Breite, Länge“."))
            .action_describe("fitSelection", LocalizedLabel::native("Frames the selected features, or all features when nothing is selected.", "Passt die Kamera auf die ausgewählten Objekte ein, ohne Auswahl auf alle."))
            .action_describe("openSource", LocalizedLabel::native("Opens the selected feature's source URL through the host.", "Öffnet die Quell-URL des ausgewählten Objekts über den Host."))
            .action_describe("proposeBoundsRegion", LocalizedLabel::native("Asks the inference service to propose a bounds region for human review; it never writes the map itself.", "Bittet den Inferenzdienst, eine Begrenzungsregion zur menschlichen Prüfung vorzuschlagen; die Karte selbst wird nie geschrieben."))
            .action_audience("toggleLayerVisibility", semio_plugin::CapabilityAudience::Chrome)
            .action_audience("fitWorld", semio_plugin::CapabilityAudience::Chrome)
            .action_audience("setCamera", semio_plugin::CapabilityAudience::Chrome)
            .action_audience("setRenderMode", semio_plugin::CapabilityAudience::Chrome)
            .action_audience("setVectorStyle", semio_plugin::CapabilityAudience::Chrome)
            .action_audience("setLodMode", semio_plugin::CapabilityAudience::Chrome)
            .action_audience("focusFeature", semio_plugin::CapabilityAudience::Chrome)
            .action_describe("moveLayer", LocalizedLabel::native("Draws the positions, routes or regions layer above or below its neighbour in this map window.", "Zeichnet die Ebene der Orte, Routen oder Gebiete in diesem Kartenfenster über oder unter ihre Nachbarebene."))
            .action_audience("moveLayer", semio_plugin::CapabilityAudience::Chrome)
            .action_audience("toggleSnapping", semio_plugin::CapabilityAudience::Chrome)
            .action_audience("setLayerStrokeScale", semio_plugin::CapabilityAudience::Chrome)
            .build_definition()
}
//#endregion 🔖️Manifest
