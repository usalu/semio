//! ✏️ Bitmap editor — two windows over one document: the authored sample on the left, the inferred
//! collapse on the right. Every command maps 1:1 onto a real `BitmapMutation` builder from the
//! schema tree; the exceptions are named and each has a reason.
//!
//! **`SetActiveColor` writes the WINDOW CONFIG, not the document.** Which palette entry a stroke
//! paints is a property of the pane, not of the artifact — two input panes over one document hold
//! two brushes.
//!
//! **`PaintStroke` is the brush TOOL, not a document verb.** A pointer stroke across a bitmap is hundreds of
//! samples; it runs through the input window's brush tool machine (`🪛️utilities/🖌️brush`), whose open
//! `ToolTransaction` lives in the window TRANSIENT between dispatches and holds ONE parametric
//! `paint-input-stroke` leaf — the sampled cells and the colour. The commit publishes that leaf as ONE edit
//! stamped with the stroke's `TransactionRef`; a cancel leaves zero trace; tool state is never config or history.
//!
//! **`Solve` starts the fill tool run.** The collapse is an inference; the snapshot has no field to
//! hold it. The fill tool publishes partial pixels on each tick; `commit-fill-solve` writes
//! `SetSolve` only when the run commits. Abort leaves the transient untouched.
//!
//! **`SetActiveExample` is one undoable batch of ordinary mutations.** It is the verb the shell's
//! navbar picker AND its automatic boot announcement dispatch, so an app that does not declare it has
//! a dead picker and a boot-time `undeclared-action` refusal in every session.
//!
//! **Every verb rides ONE app-owned retained tool factory.** `qualified_tool_proof` refuses any typed
//! command that has no exact app-owned decoder/reducer (`interactive-job.missing-owned-reducer`), and
//! `dispatch_action` resolves EVERY host action through `command_from_action`, so without the bridge
//! and the factory below the whole action roster is dispatch-dead in the live shell no matter how it
//! is classified.

use crate::editor::bitmap::commands::{media, pin_solution, set_active_example};
use crate::standards::v1::subsets::any::io::exchange::{EXPORT_FORMATS, IMPORT_EXTENSIONS};
use crate::editor::bitmap::{hand, interaction};
use crate::editor::bitmap::panels::inspection as inspection_panel;
use crate::schema::snapshot::BitmapPixel;
use crate::editor::bitmap::modes::edit;
use crate::editor::bitmap::panels::artifact as artifact_panel;
use crate::editor::bitmap::modes::edit::tools::fill as fill_tool;
use crate::editor::bitmap::modes::edit::windows::input::utilities::brush::{bitmap_brush_pointer_stroke, BitmapBrush, BitmapBrushPointer, BrushToolRequest, BITMAP_PAINT_STROKE_VERB};
use semio_framework_tool_machine::{GesturePhase, ToolAbortReason};
use crate::editor::bitmap::modes::edit::windows::{input, output};
use crate::editor::bitmap::transient::{BitmapTransient, BitmapTransientMutation, SetSolve};
use crate::mutations::{add_palette_color, change_model, change_palette_color, change_seed, change_solver, remove_palette_color, resize_input, resize_output, set_input_pixels, BitmapStrokePoint};
use crate::schema::snapshot::BitmapColor;
use crate::{BitmapMutation, BitmapSnapshot, WFC_BITMAP_DIALECT, WFC_BITMAP_DOCUMENT_SCHEMA};
use semio_framework::{ToolExecutionContract, ToolFactoryKey, ToolJobFactoryError};
use semio_plugin::retained_command::{ArtifactCommandInputs, ArtifactCommandWork, ArtifactCommandWorkStep, ArtifactRetainedCommandInputs, ArtifactRetainedCommandJob, ArtifactRetainedCommandPayload};
use semio_plugin::ActionArgDef;
use semio_plugin::ActionArgOption;
use semio_plugin::CommandDefinition;
use semio_plugin::ActionKind;
use semio_plugin::AppOperationContext;
use semio_plugin::ArtifactEditor;
use semio_plugin::ArtifactOwnedToolJobRequest;
use semio_plugin::ArtifactToolFactoryRegistry;
use semio_plugin::ArtifactToolPublicationContract;
use semio_plugin::ArtifactToolPublicationLane;
use semio_plugin::ArtifactView;
use semio_plugin::ConfigView;
use {semio_framework_artifact_reference::Dialect};
use semio_plugin::DraftView;
use semio_plugin::Editor;
use semio_plugin::EditorApp;
use semio_plugin::Emit;
use semio_plugin::EphemeralEmit;
use semio_plugin::Fault;
use semio_plugin::InteractiveJobClassification;
use semio_ui_locale::Label;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::NoConfig;
use semio_plugin::NoConfigMutation;
use semio_plugin::NoDraft;
use semio_plugin::NoDraftMutation;
use semio_plugin::NoPresence;
use semio_plugin::NoPresenceMutation;
use semio_plugin::PresenceView;
use semio_plugin::ToolRef;
use semio_plugin::TransientView;
use semio_plugin::WindowConfigMutation;
use semio_framework_value_derive::{FromValue, ToValue};
use semio_framework_2d_compute::EngineHandles;

#[path = "🎛️command-and-action-bridge/🦀️.rs"]
mod command_and_action_bridge;
pub use command_and_action_bridge::*;

#[path = "🧵️retained-commands/🦀️.rs"]
mod retained_commands;
pub use retained_commands::*;

#[path = "📝️artifact-editor/🦀️.rs"]
mod artifact_editor;
pub use artifact_editor::*;

//#region 🔖️Manifest
/// 🎬️ App-level, not window-owned: `try_build_definition` copies an unowned action onto EVERY
/// window kind, which is exactly what the shell's app-wide undeclared-action gate asks for —
/// the navbar picker and the boot announcement dispatch it from whichever pane is focused.
pub fn create_bitmap_editor() -> semio_plugin::AppDefinition {
    let builder = Editor::builder(WFC_BITMAP_DIALECT)
        .document(["semio", "wfc", "bitmap"])
        .artifact_kind(crate::artifact_kind())
        .icon_id("image")
        .mode_def(edit::definition())
        .default_mode_id(edit::WFC_BITMAP_MODE_EDIT)
        .utility(input::utilities::brush::definition())
        .window_kind_def(input::definition())
        .window_kind_def(output::definition());
    let builder = input::commands().into_iter().chain(output::commands()).fold(builder, |builder, command| builder.command(command));
    let builder = output::CANDIDATE_IDS.iter().zip(1..).fold(builder, |builder, (&id, slot): (&&str, u32)| builder.keybinding(slot.to_string(), id));
    let builder = output::CANDIDATE_IDS.iter().zip(1..).fold(builder, |builder, (&id, slot): (&&str, u32)| {
        builder.action_describe(id, LocalizedLabel::native(&format!("Pins the selected output pixels to palette colour {slot} unless a restriction excludes it."), &format!("Heftet die ausgewählten Pixel der Ausgabe an Palettenfarbe {slot} an, sofern keine Einschränkung sie ausschließt.")))
    });
    let builder = output::STEP_ACTIONS.iter().fold(builder, |builder, &(id, x, y, extend)| {
        let (en, de) = match (x, y) {
            (-1, _) => ("left", "links"),
            (1, _) => ("right", "rechts"),
            (_, -1) => ("above", "oben"),
            _ => ("below", "unten"),
        };
        let label = match extend {
            true => LocalizedLabel::native(&format!("Adds the next output pixel {en} to the selection."), &format!("Nimmt das nächste Pixel {de} in die Auswahl auf.")),
            false => LocalizedLabel::native(&format!("Moves the selection to the next output pixel {en}."), &format!("Bewegt die Auswahl zum nächsten Pixel {de}.")),
        };
        builder.action_describe(id, label)
    });
    builder
        .action_with(semio_plugin::ActionDefinition { in_palette: false, ..semio_plugin::ActionDefinition::bounded_catalog(fill_tool::COMMIT_SOLVE_ACTION_ID, LocalizedLabel::native("Commit Fill Solve", "Füllen übernehmen"), ActionKind::Mutation) })
        .action_interactive_job(fill_tool::COMMIT_SOLVE_ACTION_ID, InteractiveJobClassification::Migrated)
        .default_layout(edit::layout())
        .panel_tab_def(artifact_panel::definition())
        .panel_tab_def(inspection_panel::definition())
        .interaction(interaction::definition())
        .tool(fill_tool::definition(output::WFC_BITMAP_WINDOW_OUTPUT))
        .tool(fill_tool::collapse_definition(output::WFC_BITMAP_WINDOW_OUTPUT))
        .mode_tools(edit::WFC_BITMAP_MODE_EDIT, vec![::semio_framework_async::poll::resolve_ready(ToolRef::new(fill_tool::TOOL_ID)), ::semio_framework_async::poll::resolve_ready(ToolRef::new(fill_tool::COLLAPSE_TOOL_ID))])
        .command(CommandDefinition::new("setActiveExample", LocalizedLabel::native("Load Example", "Beispiel laden"), "document", "panel-left", ActionKind::Mutation))
        .action_destructive("setActiveExample")
        .action_destructive("remove-palette-color")
        .command_args(
            "setActiveExample",
            vec![ActionArgDef::select(
                "exampleId",
                LocalizedLabel::native("Example", "Beispiel"),
                vec![
                    ActionArgOption::new(crate::examples::rooms_16::ID, crate::examples::rooms_16::label()),
                    ActionArgOption::new(crate::examples::flowers_24::ID, crate::examples::flowers_24::label()),
                ],
            )
            .required()
            .default_value(&set_active_example::BITMAP_EXAMPLE_BOOT_ID)],
        )
        .action_interactive_job("setActiveExample", InteractiveJobClassification::Migrated)
        .action_destructive("keep-preview")
        .command(CommandDefinition::new("exportMedia", LocalizedLabel::native("Export…", "Exportieren…"), "transfer", "download", ActionKind::Shell))
        .command(CommandDefinition::new("loadMediaRequest", LocalizedLabel::native("Import Picture or Document…", "Bild oder Dokument importieren…"), "transfer", "upload", ActionKind::Shell))
        .command(CommandDefinition::bounded_catalog("importMediaFile", LocalizedLabel::native("Import File", "Datei importieren"), "transfer", ActionKind::Mutation).with_in_palette(false))
        .command_args("exportMedia", vec![ActionArgDef::select("format", LocalizedLabel::native("Format", "Format"), EXPORT_FORMATS.iter().map(|format| ActionArgOption::new(*format, export_format_label(format))).collect::<Vec<_>>()).required().default_value(&"png")])
        .command_args("importMediaFile", ActionArgDef::file_drop(&IMPORT_EXTENSIONS, media::BITMAP_FILE_RAW_BYTES))
        .action_destructive("importMediaFile")
        .action_interactive_job("exportMedia", InteractiveJobClassification::Migrated)
        .action_interactive_job("loadMediaRequest", InteractiveJobClassification::Migrated)
        .action_interactive_job("importMediaFile", InteractiveJobClassification::Migrated)
        .action_describe("exportMedia", LocalizedLabel::native("Downloads the solved output as a picture or drawing, or the whole document as JSON or text. Pictures need a solved output.", "Lädt die gelöste Ausgabe als Bild oder Zeichnung herunter, oder das ganze Dokument als JSON oder Text. Bilder brauchen eine gelöste Ausgabe."))
        .action_describe("loadMediaRequest", LocalizedLabel::native("Opens the host's file picker for a picture that becomes the input sample, or for a JSON or text document that replaces this one.", "Öffnet die Dateiauswahl des Hosts für ein Bild, das zum Eingabemuster wird, oder für ein JSON- oder Textdokument, das dieses ersetzt."))
        .action_describe("importMediaFile", LocalizedLabel::native("Puts an opened picture or document into this one as one undoable edit and names what was not carried over.", "Übernimmt ein geöffnetes Bild oder Dokument als eine rückgängig machbare Änderung in dieses und nennt, was nicht übernommen wurde."))
        .keybinding("arrowleft", "select-left")
        .keybinding("arrowright", "select-right")
        .keybinding("arrowup", "select-up")
        .keybinding("arrowdown", "select-down")
        .keybinding("shift+arrowleft", "extend-left")
        .keybinding("shift+arrowright", "extend-right")
        .keybinding("shift+arrowup", "extend-up")
        .keybinding("shift+arrowdown", "extend-down")
        .keybinding("mod+a", "select-all-cells")
        .keybinding("delete,backspace", "release-cells")
        .keybinding("shift+u", "release-cells")
        .keybinding("shift+enter", "collapse-selected")
        .keybinding("shift+k", "keep-preview")
        .action_describe("select-all-cells", LocalizedLabel::native("Selects every output pixel; the document is not changed.", "Wählt alle Pixel der Ausgabe aus; das Dokument bleibt unverändert."))
        .action_describe("pick-color", LocalizedLabel::native("Makes the palette colour of the sample pixel at x, y the active paint colour.", "Macht die Palettenfarbe des Musterpixels an x, y zur aktiven Malfarbe."))
        .action_describe("fill-region", LocalizedLabel::native("Fills the connected area of equal colour around the sample pixel at x, y with one palette colour.", "Füllt die zusammenhängende gleichfarbige Fläche um das Musterpixel an x, y mit einer Palettenfarbe."))
        .action_describe("set-input-pixels", LocalizedLabel::native("Overwrites a rectangle of the input sample at x, y with the given palette indices (base64, one byte per pixel, row by row); the solve learns its patterns from this sample.", "Überschreibt ein Rechteck des Eingabemusters an x, y mit den angegebenen Palettenindizes (Base64, ein Byte pro Pixel, zeilenweise); der Löser lernt seine Muster aus diesem Beispiel."))
        .action_describe("resize-input", LocalizedLabel::native("Resizes the input sample to the given width and height; growing pads the new right and bottom margin with palette colour 0, shrinking drops the pixels outside.", "Ändert die Größe des Eingabemusters; beim Vergrößern wird der neue rechte und untere Rand mit Palettenfarbe 0 gefüllt, beim Verkleinern fallen die Pixel außerhalb weg."))
        .action_describe("add-palette-color", LocalizedLabel::native("Inserts an RGBA colour into the palette at the given index and renumbers every pixel and pin that used that index or a higher one.", "Fügt der Palette an der angegebenen Position eine RGBA-Farbe hinzu und nummeriert alle Pixel und Anheftungen um, die diesen oder einen höheren Index verwenden."))
        .action_describe("change-palette-color", LocalizedLabel::native("Recolours one palette entry in place to the given RGBA value; every pixel and pin using that index changes colour with it.", "Färbt einen Paletteneintrag direkt auf den angegebenen RGBA-Wert um; alle Pixel und Anheftungen mit diesem Index ändern ihre Farbe mit."))
        .action_describe("remove-palette-color", LocalizedLabel::native("Removes one palette colour and renumbers the entries above it; refused while any pixel or pin still uses the colour.", "Entfernt eine Palettenfarbe und nummeriert die darüberliegenden Einträge um; wird abgelehnt, solange noch ein Pixel oder eine Anheftung die Farbe verwendet."))
        .action_describe("set-active-color", LocalizedLabel::native("Arms the palette colour the input window's brush paints with; only this window's brush state changes, not the document.", "Wählt die Palettenfarbe, mit der der Pinsel des Eingabefensters malt; nur der Pinselzustand dieses Fensters ändert sich, nicht das Dokument."))
        .action_describe("change-model", LocalizedLabel::native("Sets the overlapping model the solve learns from the sample: pattern size N, how many of the sample's 8 rotations and reflections to use, whether the sample wraps around, and an optional ground colour.", "Legt das überlappende Modell fest, das der Löser aus dem Muster lernt: Mustergröße N, wie viele der 8 Drehungen und Spiegelungen genutzt werden, ob das Muster umläuft, und eine optionale Bodenfarbe."))
        .action_describe("change-seed", LocalizedLabel::native("Sets the random seed the solve starts from; the same seed and model always produce the same output bitmap.", "Legt den Zufallsstartwert des Lösers fest; derselbe Startwert und dasselbe Modell erzeugen immer dieselbe Ausgabebitmap."))
        .action_describe("change-solver", LocalizedLabel::native("Sets how the solve searches: the cell-picking heuristic, the optional backtrack budget, the restart schedule and the number of attempts; the same seed, model and settings always produce the same output bitmap.", "Legt fest, wie der Löser sucht: die Zellwahl, das optionale Rücksprungbudget, den Neustartplan und die Anzahl der Versuche; derselbe Startwert, dasselbe Modell und dieselben Einstellungen erzeugen immer dieselbe Ausgabebitmap."))
        .action_describe("solve", LocalizedLabel::native("Starts the fill tool run that generates the output bitmap from the input sample; the result stays a preview until it is kept, so the document does not change.", "Startet den Füll-Werkzeuglauf, der aus dem Eingabemuster die Ausgabebitmap erzeugt; das Ergebnis bleibt eine Vorschau, bis es übernommen wird, das Dokument ändert sich nicht."))
        .action_describe("commit-fill-solve", LocalizedLabel::native("Hands a finished fill run's pixels and contradiction flag to the output window's preview; the document is not changed, Keep Result keeps it.", "Übergibt die Pixel und das Widerspruchskennzeichen eines fertigen Füll-Laufs an die Vorschau des Ausgabefensters; das Dokument ändert sich nicht, erst „Ergebnis übernehmen“ schreibt es hinein."))
        .action_describe("resize-output", LocalizedLabel::native("Sets the width, height and wrap-around of the bitmap the solve generates; pins outside the new size are removed.", "Legt Breite, Höhe und Umlauf der Bitmap fest, die der Löser erzeugt; Anheftungen außerhalb der neuen Größe werden entfernt."))
        .action_describe("pin-cells", LocalizedLabel::native("Pins the given output pixels (else the selected ones) to one palette colour before solving; restrictions stay, and a colour a restriction excludes is refused.", "Heftet die angegebenen Ausgabepixel (sonst die gewählten) vor dem Lösen an eine Palettenfarbe an; Einschränkungen bleiben, und eine durch eine Einschränkung ausgeschlossene Farbe wird abgelehnt."))
        .action_describe("restrict-cells", LocalizedLabel::native("Narrows the given output pixels (else the selected ones) to the listed palette colours and drops only a pin they exclude; the solve chooses among them.", "Schränkt die angegebenen Ausgabepixel (sonst die gewählten) auf die genannten Palettenfarben ein und löst nur eine dadurch ausgeschlossene Anheftung; der Löser wählt unter ihnen."))
        .action_describe("release-cells", LocalizedLabel::native("Drops the pins and restrictions of the given output pixels, else of the selected ones, else of all pixels.", "Entfernt Anheftungen und Einschränkungen der angegebenen Ausgabepixel, sonst der gewählten, sonst aller."))
        .action_describe("collapse-selected", LocalizedLabel::native("Runs the solve for the given output pixels (else the selected ones) only; every other pixel stays open but consistent. The result stays a preview until it is kept.", "Führt den Löser nur für die angegebenen Ausgabepixel (sonst die gewählten) aus; alle anderen bleiben offen, aber widerspruchsfrei. Das Ergebnis bleibt eine Vorschau, bis es übernommen wird."))
        .action_describe("setActiveExample", LocalizedLabel::native("Replaces the whole document (sample, palette, model, output size, seed and pins) with one of the plugin's bundled bitmap examples, by example id.", "Ersetzt das gesamte Dokument (Muster, Palette, Modell, Ausgabegröße, Startwert und Anheftungen) durch eines der mitgelieferten Bitmap-Beispiele, anhand der Beispiel-Id."))
        .action_describe("keep-preview", LocalizedLabel::native("Turns the shown solve into pins as one edit, for the given or selected pixels, else for every decided pixel; a contradiction is refused.", "Macht aus der gezeigten Lösung in einer Änderung Anheftungen, für die angegebenen oder gewählten Pixel, sonst für jedes entschiedene Pixel; ein Widerspruch wird abgelehnt."))
        .action_describe("paint-stroke", LocalizedLabel::native("Paints one brush stroke on the input sample: the cells at the given points, joined by straight lines of cells, take the given palette colour (else the input window's armed colour); cells outside the sample are skipped. The whole stroke is one undoable edit whose points and colour can be edited in history.", "Malt einen Pinselstrich auf das Eingabemuster: Die Zellen an den angegebenen Punkten, verbunden durch gerade Zellenlinien, erhalten die angegebene Palettenfarbe (sonst die gewählte Farbe des Eingabefensters); Zellen außerhalb des Musters werden übersprungen. Der ganze Strich ist ein rückgängig machbarer Schritt, dessen Punkte und Farbe im Verlauf bearbeitet werden können."))
        .build_definition()
}
/// 🏷️ What each export format keeps.
fn export_format_label(format: &str) -> LocalizedLabel {
    let (en, de) = match format {
        "png" => ("PNG — solved output, lossless", "PNG – gelöste Ausgabe, verlustfrei"),
        "jpg" => ("JPEG — solved output, lossy and without transparency", "JPEG – gelöste Ausgabe, verlustbehaftet und ohne Transparenz"),
        "gif" => ("GIF — solved output, without partial transparency", "GIF – gelöste Ausgabe, ohne Teiltransparenz"),
        "bmp" => ("BMP — solved output, without transparency", "BMP – gelöste Ausgabe, ohne Transparenz"),
        "tiff" => ("TIFF — solved output, lossless", "TIFF – gelöste Ausgabe, verlustfrei"),
        "svg" => ("SVG — solved output as rectangles", "SVG – gelöste Ausgabe als Rechtecke"),
        "pdf" => ("PDF — solved output as rectangles", "PDF – gelöste Ausgabe als Rechtecke"),
        "json" => ("JSON — the whole document", "JSON – das ganze Dokument"),
        _ => ("Text — the whole document", "Text – das ganze Dokument"),
    };
    LocalizedLabel::native(en, de)
}
//#endregion 🔖️Manifest

//#region 🧪️Tests

//#endregion 🧪️Tests
