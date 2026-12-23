//! 📋️ Manifest: the hidden operation and view action builders and `create_sourcing_curation_app`.

use super::*;
use crate::editor::sourcing::editor_vocabulary::{DEMO_STOCK_EXAMPLE_ID, EMPTY_EXAMPLE_ID, SOURCING_OBJECT_GRANULARITY, SOURCING_ROWS_DOMAIN, STOCK_FROM_CATALOGUE_DESCRIPTION, sourcing_curation_io};

//#region 🔖️Manifest
/// 🙈️ An internal document operation kept out of the command palette — the curation/DnD arms that mutate
/// the persisted `CurationSnapshot` but are only ever dispatched from window chrome.
fn hidden_operation(id: &str, label: impl Into<LocalizedLabel>) -> CommandDefinition {
    CommandDefinition { in_palette: false, ..CommandDefinition::bounded_catalog(id, label, "document", ActionKind::Mutation) }
}

/// 🙈️👁️ The filter and sort arms emit ONLY `config_mutations` that the pool and the curated window both read, so (unlike
/// `hidden_operation` above) they're declared `ActionKind::View` app commands, letting `VcsArtifactApp`'s
/// kind-discipline check actually enforce "must not emit document operations".
fn hidden_view_command(id: &str, label: impl Into<LocalizedLabel>) -> CommandDefinition {
    CommandDefinition { in_palette: false, ..CommandDefinition::bounded_catalog(id, label, "appearance", ActionKind::View) }
}

/// 🧱️ The manifest stitch: one call per taxonomy node, each sourced from that node's own `definition()`.
///
/// 🚧️ SDK GAP (contract §2.4): `EditorBuilder` has no `.example(...)`/`.workflow(...)` — the
/// pre-migration `App { definition, examples }` split means `.editor::<E>(def: AppDefinition)` only
/// ever registers an empty `examples` list. The two demo examples this app used to register here
/// (`DEMO_STOCK_EXAMPLE_ID`/`EMPTY_EXAMPLE_ID`) are dropped from `AppDefinition`, not ported — they
/// stay reachable through the `setActiveExample` action (`action_args` below) and this subset's own
/// `📚️examples` facet, just no longer wired into the manifest's `examples` list. See
/// `📓️w2-cad-report.md`'s "SDK gaps found" #4 for the same gap hit by the pilot packet.
pub fn create_sourcing_curation_app() -> AppDefinition {
    Editor::builder(crate::SOURCING_DIALECT)
            .command({
                let mut definition = CommandDefinition { in_palette: false, ..CommandDefinition::bounded_catalog("setContributions", LocalizedLabel::native("Set Contributions", "Beiträge festlegen"), "host", ActionKind::View).with_args([ActionArgDef::text("json", LocalizedLabel::native("Contributions", "Beiträge"))]) };
                definition.semantics.execution.interactive_job = InteractiveJobClassification::Migrated;
                definition
            })
            .action_interactive_job("setContributions", InteractiveJobClassification::Migrated)
            .document(["semio", "sourcing", "curation"])
            .terminology("reuse")
            .terminology_document("reuse", [LocalizedLabel::native("Designing with Existing Stock", "Entwerfen mit Bestand"), LocalizedLabel::native("Select", "Aussuchen")])
            .artifact_kind(crate::artifact_kind())
            .artifact_kind(ArtifactKindSpec {
                id: "catalogue.kinds".into(),
                label: LocalizedLabel::native("Kind Catalogue", "Typenkatalog"),
                source_format: "catalogue.kinds".into(),
                component_kind: "catalogue".into(),
                dimension: "data".into(),
                media_capability: OsMediaCapability::MeshOnly,
                media_type: MediaType { class: MediaClass::Kit, form: MediaForm::Type },
                schema: "catalogue.kinds".into(),
                export_formats: vec![],
                import_formats: vec![],
                export_stdio_kinds: crate::standards::v1::subsets::any::io::tables::CURATION_EXPORT_STDIO_KINDS.iter().map(|kind| (*kind).into()).collect(),
                import_stdio_kinds: crate::standards::v1::subsets::any::io::tables::CURATION_IMPORT_STDIO_KINDS.iter().map(|kind| (*kind).into()).collect(),
    })
            .artifact_kind(ArtifactKindSpec {
                id: "kit.catalog".into(),
                label: LocalizedLabel::native("Kit Catalogue", "Bausatzkatalog"),
                source_format: "kit.catalog".into(),
                component_kind: "catalogue".into(),
                dimension: "data".into(),
                media_capability: OsMediaCapability::MeshOnly,
                media_type: MediaType { class: MediaClass::Kit, form: MediaForm::Type },
                schema: "kit.catalog".into(),
                export_formats: vec![],
                import_formats: vec![],
                export_stdio_kinds: crate::standards::v1::subsets::any::io::tables::CURATION_EXPORT_STDIO_KINDS.iter().map(|kind| (*kind).into()).collect(),
                import_stdio_kinds: crate::standards::v1::subsets::any::io::tables::CURATION_IMPORT_STDIO_KINDS.iter().map(|kind| (*kind).into()).collect(),
    })
            .icon_id("library")
            .mode_def(edit::definition())
            .default_mode_id(edit::SOURCING_CURATION_MODE_CURATION)
            .window_kind_def(pool::definition())
            .window_kind_def(curated::definition())
            .window_kind_def(preview::definition())
            .window_kind_def(grid::definition())
            .default_layout(edit::layout())
            .panel_tab_def(artifact_panel::definition())
            .interaction(InteractionDefinition {
                id: SOURCING_ROWS_DOMAIN.into(),
                label: LocalizedLabel::native("Rows", "Zeilen"),
                granularities: vec![GranularityDefinition { id: SOURCING_OBJECT_GRANULARITY.into(), label: LocalizedLabel::native("Object", "Objekt"), icon_id: "box".into() }],
                hierarchy: HierarchyProvider::Topology,
                hover: HoverSpec::default(),
                selection: SelectionSpec {
                    modes: vec![SelectionMode::Single, SelectionMode::Multiple],
                    methods: vec![SelectionMethod::Pick, SelectionMethod::Rectangle, SelectionMethod::Lasso],
                    merges: vec![MergeMode::Replace, MergeMode::Additive, MergeMode::Subtractive, MergeMode::Invertive, MergeMode::Range],
                    transitive: false,
                    broadcast: true,
                },
            })
            .window_kind_interactions(pool::SOURCING_CURATION_WINDOW_POOL, vec![InteractionRef::new("rows")])
            .window_kind_interactions(curated::SOURCING_CURATION_WINDOW_CURATED, vec![InteractionRef::new("rows")])
            .window_kind_interactions(grid::SOURCING_CURATION_WINDOW_GRID, vec![InteractionRef::new("rows")])
            .window_kind_interactions(preview::SOURCING_CURATION_WINDOW_PREVIEW, vec![InteractionRef::new("rows")])
            .utility(semio_plugin::UtilityDefinition::new(crate::editor::sourcing::editor_vocabulary::SOURCING_UTILITY_SELECT, LocalizedLabel::native("Select", "Auswählen"), "mouse-pointer"))
            .utility(semio_plugin::UtilityDefinition::new(crate::editor::sourcing::editor_vocabulary::SOURCING_UTILITY_SELECT_LASSO, LocalizedLabel::native("Lasso Select", "Lasso-Auswahl"), "lasso"))
            .window_kind_utilities(grid::SOURCING_CURATION_WINDOW_GRID, vec![crate::editor::sourcing::editor_vocabulary::SOURCING_UTILITY_SELECT.into(), crate::editor::sourcing::editor_vocabulary::SOURCING_UTILITY_SELECT_LASSO.into()])
            .command(CommandDefinition::new("setActiveExample", LocalizedLabel::native("Set Active Example", "Aktives Beispiel festlegen"), "document", "panel-left", ActionKind::Mutation))
            .action_destructive("setActiveExample")
            .app_command("stockFromCatalogue", LocalizedLabel::native("Stock From Catalogue", "Bestand aus Katalog"), "document", ActionKind::Mutation)
            .command(hidden_operation("loadDocumentJson", LocalizedLabel::native("Load Document JSON", "Dokument-JSON laden")))
            .action_destructive("loadDocumentJson")
            .command(hidden_operation("curationAdd", LocalizedLabel::native("Curation Add", "Kuratierung hinzufügen")))
            .command(CommandDefinition::bounded_catalog("curationSetCount", LocalizedLabel::native("Curation Set Count", "Kuratierte Anzahl festlegen"), "document", ActionKind::Mutation))
            .command(hidden_operation("curationRemove", LocalizedLabel::native("Curation Remove", "Kuratierung entfernen")))
            .action_destructive("curationRemove")
            .command(hidden_operation("dropOnPool", LocalizedLabel::native("Drop On Pool", "Auf Pool ablegen")))
            .action_audience("dropOnPool", semio_plugin::CapabilityAudience::Input)
            .command(hidden_operation("dropOnCurated", LocalizedLabel::native("Drop On Curated", "Auf Kuratiert ablegen")))
            .action_audience("dropOnCurated", semio_plugin::CapabilityAudience::Input)
            .command(hidden_view_command("setFilterQuery", LocalizedLabel::native("Set Filter Query", "Filterabfrage festlegen")))
            .command(hidden_view_command("setFilterModule", LocalizedLabel::native("Set Filter Module", "Filtermodul festlegen")))
            .command(hidden_view_command("setFilterTypology", LocalizedLabel::native("Set Filter Typology", "Filtertypologie festlegen")))
            .command(hidden_view_command("setFilterMinAvailability", LocalizedLabel::native("Set Filter Min Availability", "Mindestverfügbarkeit festlegen")))
            .command(hidden_view_command("sortTable", LocalizedLabel::native("Sort Table", "Tabelle sortieren")))
            .view_action("setGridInstanceDisplay", LocalizedLabel::native("Set Grid Instance Display", "Raster-Instanzdarstellung festlegen"))
            .command(CommandDefinition::new("exportCurationFile", LocalizedLabel::native("Export Curation", "Kuratierung exportieren"), "transfer", "download", ActionKind::Shell))
            .command(CommandDefinition::new("openCurationFile", LocalizedLabel::native("Import Curation", "Kuratierung importieren"), "transfer", "upload", ActionKind::Shell))
            .command(hidden_operation("importCurationFile", LocalizedLabel::native("Import Curation File", "Kuratierungsdatei importieren")))
            .action_audience("importCurationFile", semio_plugin::CapabilityAudience::Input)
            .command_args(
                "exportCurationFile",
                vec![ActionArgDef::select(
                    "format",
                    LocalizedLabel::native("Format", "Format"),
                    crate::standards::v1::subsets::any::io::exchange::export_formats().into_iter().map(|format| ActionArgOption::new(format, LocalizedLabel::native(&format.to_ascii_uppercase(), &format.to_ascii_uppercase()))).collect(),
                )
                .default_value(&"xlsx")],
            )
            .command_args("importCurationFile", ActionArgDef::file_drop(&crate::standards::v1::subsets::any::io::exchange::import_extensions().iter().map(String::as_str).collect::<Vec<_>>(), crate::editor::sourcing::commands::files::CURATION_FILE_RAW_BYTES))
            .command_args(
                "setActiveExample",
                vec![ActionArgDef::select(
                    "exampleId",
                    LocalizedLabel::native("Example", "Beispiel"),
                    std::iter::once(ActionArgOption::new(EMPTY_EXAMPLE_ID, LocalizedLabel::native("No example", "Kein Beispiel"))).chain(crate::editor::sourcing::editor_vocabulary::examples().iter().map(|example| ActionArgOption::new(example.id(), example.label().clone()))).collect(),
                )
                .default_value(&DEMO_STOCK_EXAMPLE_ID)],
            )
            .command_args(
                "curationSetCount",
                vec![
                    ActionArgDef::text("objectId", LocalizedLabel::native("Object", "Objekt")).required(),
                    ActionArgDef::number("delta", LocalizedLabel::native("Delta", "Delta")),
                    ActionArgDef::number("value", LocalizedLabel::native("Value", "Wert")),
                ],
            )
            .io(sourcing_curation_io())
            .action_interactive_job("exportCurationFile", InteractiveJobClassification::Migrated)
            .action_interactive_job("openCurationFile", InteractiveJobClassification::Migrated)
            .action_interactive_job("importCurationFile", InteractiveJobClassification::Migrated)
            .action_describe("exportCurationFile", LocalizedLabel::native("Downloads the curated selection as CSV, TSV, XLSX, JSON, TXT or ZIP; what a format cannot hold is reported.", "Lädt die kuratierte Auswahl als CSV, TSV, XLSX, JSON, TXT oder ZIP herunter; was ein Format nicht halten kann, wird gemeldet."))
            .action_describe("openCurationFile", LocalizedLabel::native("Opens a file and merges its curated counts into the curation by object id, as one undoable edit.", "Öffnet eine Datei und führt ihre kuratierten Anzahlen anhand der Objekt-Id in einem rückgängig machbaren Schritt in die Kuratierung ein."))
            .action_describe("importCurationFile", LocalizedLabel::native("Merges the counts of a handed-over file into the curation by object id; unknown ids and unreadable numbers are reported by row.", "Führt die Anzahlen einer übergebenen Datei anhand der Objekt-Id in die Kuratierung ein; unbekannte Ids und unlesbare Zahlen werden je Zeile gemeldet."))
            .action_interactive_job("loadDocumentJson", InteractiveJobClassification::Migrated)
            .action_interactive_job("setActiveExample", InteractiveJobClassification::Migrated)
            .action_interactive_job("stockFromCatalogue", InteractiveJobClassification::Migrated)
            .action_interactive_job("curationAdd", InteractiveJobClassification::Migrated)
            .action_interactive_job("curationSetCount", InteractiveJobClassification::Migrated)
            .action_interactive_job("curationRemove", InteractiveJobClassification::Migrated)
            .action_interactive_job("dropOnPool", InteractiveJobClassification::Migrated)
            .action_interactive_job("dropOnCurated", InteractiveJobClassification::Migrated)
            .action_interactive_job("setFilterQuery", InteractiveJobClassification::Migrated)
            .action_interactive_job("setFilterModule", InteractiveJobClassification::Migrated)
            .action_interactive_job("setFilterTypology", InteractiveJobClassification::Migrated)
            .action_interactive_job("setFilterMinAvailability", InteractiveJobClassification::Migrated)
            .action_interactive_job("sortTable", InteractiveJobClassification::Migrated)
            .action_interactive_job("setGridInstanceDisplay", InteractiveJobClassification::Migrated)
            .action_args(
                "setGridInstanceDisplay",
                vec![ActionArgDef::select(
                    "value",
                    LocalizedLabel::native("Instance display", "Instanzdarstellung"),
                    vec![
                        ActionArgOption::new("line-behind", LocalizedLabel::native("Line behind grid", "Linie hinter Raster")),
                        ActionArgOption::new("representative", LocalizedLabel::native("Representative only", "Nur Vertreter")),
                        ActionArgOption::new("representative-with-count", LocalizedLabel::native("Representative and count", "Vertreter und Anzahl")),
                    ],
                )],
            )
            .action_describe("setActiveExample", LocalizedLabel::native("Replaces the whole curation with one of the bundled example stocks or the empty curation, by example id.", "Ersetzt die gesamte Kuratierung durch einen der mitgelieferten Beispielbestände oder die leere Kuratierung, anhand der Beispiel-Id."))
            .action_describe("stockFromCatalogue", LocalizedLabel::native(STOCK_FROM_CATALOGUE_DESCRIPTION.0, STOCK_FROM_CATALOGUE_DESCRIPTION.1))
            .action_destructive("stockFromCatalogue")
            .action_describe("loadDocumentJson", LocalizedLabel::native("Loads the whole curation, outside history, from one decoded from the given JSON document; oversized or schema-mismatched JSON is refused.", "Lädt die gesamte Kuratierung außerhalb des Verlaufs aus dem angegebenen JSON-Dokument; zu großes oder schemafremdes JSON wird abgelehnt."))
            .action_describe("curationAdd", LocalizedLabel::native("Adds one more of the given stock object to the curated selection, at most up to its available quantity.", "Nimmt ein weiteres Exemplar des angegebenen Bestandsobjekts in die Kuratierung auf, höchstens bis zur verfügbaren Menge."))
            .action_describe("curationSetCount", LocalizedLabel::native("Sets how many of one stock object are curated, by a relative delta or an absolute value clamped to its availability; zero removes it from the curation.", "Legt fest, wie viele Exemplare eines Bestandsobjekts kuratiert sind, per relativer Änderung oder absolutem Wert bis zur Verfügbarkeit; null entfernt es aus der Kuratierung."))
            .action_describe("curationRemove", LocalizedLabel::native("Removes one stock object from the curated selection entirely; the stock itself is unchanged.", "Entfernt ein Bestandsobjekt vollständig aus der Kuratierung; der Bestand selbst bleibt unverändert."))
            .action_describe("setGridInstanceDisplay", LocalizedLabel::native("Chooses how object instances are shown in the curation grid window; only that window's view changes.", "Wählt, wie Objektinstanzen im Kuratierungs-Rasterfenster dargestellt werden; nur die Ansicht dieses Fensters ändert sich."))
            .build_definition()
}
//#endregion 🔖️Manifest
