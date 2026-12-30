//! 🖐️ The handcrafted DIN 4108 workspace shared by the editor and the viewer: the modes Component build-up (Bauteilaufbau), Moisture protection (Feuchteschutz), Summer heat protection (Sommerlicher Wärmeschutz) and Thermal bridges (Wärmebrücken), the window tree of each mode and device class, and the four signature windows (layer stack with U-value, temperature profile with Glaser diagram, solar input value S, linear thermal transmittance ψ). The viewer passes no controller, so the same rows read as text.
//!
//! 🔗️ Spec: `GET-NORM-PLUGIN-WORKING-END-TO-END/handcrafted-norm-uis-2026-12-07.md`; building blocks: `semio_s_plugin_norm_app_surface::{Workspace, handcrafted_panels, render_signature_window}`; edits go through the `setField`, `insertItem` and `removeItem` commands of the editor.

use semio_framework_value::{DslValue, ToValue};
use semio_plugin::{BuiltNode, TreeWindows, UiAssemblyResult, ViewModel};
use semio_s_artifact_norm_din4108_model::{Din4108Snapshot, EnvelopeElement, ThermalZone};
use semio_s_artifact_norm_din4108_scene::choices;
use semio_s_plugin_norm_app_surface::handcrafted_panels::status_word;
use semio_s_plugin_norm_app_surface::{blocks, NormFieldMetaFn, SignatureContext, Workspace};
use semio_s_plugin_norm_compliance::design_case::InputChoice;
use semio_s_plugin_norm_compliance::{just_over_percent, CheckReport, CheckResult, UnitSystem};
use semio_ui_locale::Locale;

//#region 🔖️Ids
pub const VARIANT: &str = "din4108";
pub const INTERACTION_DOMAIN: &str = "norm.din4108";
pub const MODE_BUILDUP: &str = "buildup";
pub const MODE_MOISTURE: &str = "moisture";
pub const MODE_SUMMER: &str = "summer";
pub const MODE_BRIDGES: &str = "bridges";
pub const LAYER_STACK: &str = "layer-stack";
pub const MOISTURE: &str = "moisture";
pub const SOLAR_INPUT: &str = "solar-input";
pub const THERMAL_BRIDGES: &str = "thermal-bridges";
const PROPERTIES: &str = "properties";
const OUTLINER: &str = "outliner";
const VIEWPORT: &str = "viewport";
const DIAGRAMS: &str = "diagrams";

/// 🪟️ The signature windows with their title and icon, in mode order.
pub const SIGNATURE: [(&str, (&str, &str), &str); 4] = [
    (LAYER_STACK, ("Layer build-up with U-value", "Bauteilaufbau mit U-Wert"), "layers"),
    (MOISTURE, ("Moisture protection (Glaser)", "Feuchteschutz (Glaser-Verfahren)"), "droplets"),
    (SOLAR_INPUT, ("Solar input value S", "Sonneneintragskennwert S"), "sun"),
    (THERMAL_BRIDGES, ("Thermal bridges ψ", "Wärmebrücken ψ"), "split"),
];
//#endregion 🔖️Ids

//#region 🔖️Workspace
/// 🧭️ The workspace of the editor (`editor`) or of the read-only viewer: four modes in the order of the clause groups of the standard, build-up first, then moisture, summer heat and thermal bridges.
pub fn workspace(editor: bool) -> Workspace {
    Workspace {
        variant: VARIANT,
        modes: vec![
            blocks::docked(!editor, MODE_BUILDUP, "Component build-up", "Bauteilaufbau", "layers", LAYER_STACK, &[VIEWPORT], &[PROPERTIES, OUTLINER]),
            blocks::docked(!editor, MODE_MOISTURE, "Moisture protection", "Feuchteschutz", "droplets", MOISTURE, &[], &[OUTLINER, PROPERTIES]),
            blocks::docked(!editor, MODE_SUMMER, "Summer heat protection", "Sommerlicher Wärmeschutz", "sun", SOLAR_INPUT, &[VIEWPORT], &[PROPERTIES, OUTLINER]),
            blocks::docked(!editor, MODE_BRIDGES, "Thermal bridges", "Wärmebrücken", "split", THERMAL_BRIDGES, &[DIAGRAMS], &[PROPERTIES]),
        ],
    }
}
//#endregion 🔖️Workspace

//#region 🔖️Render
/// 🎛️ What every signature window reads: the document, its settled report, the controller of the editor (`None` in the viewer), the field meta of the editor, the locale and the entity the windows follow.
#[derive(Clone, Copy)]
pub struct Cx<'a> {
    pub document: &'a Din4108Snapshot,
    pub report: &'a CheckReport,
    pub controller: Option<&'static str>,
    pub meta_fn: Option<NormFieldMetaFn>,
    pub locale: Locale,
    pub focus: Option<&'a str>,
}

fn base_of(id: &str) -> &str {
    id.split(['#', ':']).next().unwrap_or(id)
}

impl<'a> Cx<'a> {
    /// 🗣️ English or German text.
    pub fn say(&self, en: &str, de: &str) -> String {
        semio_s_plugin_norm_app_surface::chrome(en, de, self.locale)
    }

    /// 🔢️ A number to `precision` places in the decimal notation of the locale.
    pub fn num(&self, value: f64, precision: u16) -> String {
        semio_s_plugin_norm_app_surface::format_number(value, precision, self.locale)
    }

    /// 🧭️ The signature context over the document tree and the tree windows of the body.
    pub fn signature<'t>(&self, tree: &'t DslValue, windows: &'t TreeWindows<'t>) -> SignatureContext<'t> {
        SignatureContext { tree, controller: self.controller, meta_fn: self.meta_fn, locale: self.locale, system: UnitSystem::Engineering, windows }
    }

    /// 🎯️ The envelope element the windows follow: the focused one, else the first element with layers, else the first element.
    pub fn element(&self) -> Option<&'a EnvelopeElement> {
        let focused = self.focus.and_then(|id| self.document.elements.iter().find(|element| element.id == base_of(id)));
        focused.or_else(|| self.document.elements.iter().find(|element| !element.layers.is_empty())).or_else(|| self.document.elements.first())
    }

    /// 🎯️ The thermal zone the windows follow: the focused one, else the first zone with windows, else the first zone.
    pub fn zone(&self) -> Option<&'a ThermalZone> {
        let focused = self.focus.and_then(|id| self.document.zones.iter().find(|zone| zone.id == base_of(id)));
        focused.or_else(|| self.document.zones.iter().find(|zone| !zone.windows.is_empty())).or_else(|| self.document.zones.first())
    }

    /// 🔎️ The check with `id`.
    pub fn check(&self, id: &str) -> Option<&'a CheckResult> {
        self.report.checks.iter().find(|check| check.id == id)
    }

    /// 📶️ A utilisation in whole percent, `> 9999` from the hundredfold of the limit on (a limit of 0 has no ratio), with one decimal rounded up when it lies just above the limit, so that a failed row never reads 100 %.
    pub fn percent(&self, ratio: f64) -> String {
        if ratio >= 100.0 {
            return format!("> {}", self.num(9999.0, 0));
        }
        just_over_percent(ratio).and_then(|text| text.parse().ok()).map_or_else(|| self.num(ratio * 100.0, 0), |percent| self.num(percent, 1))
    }

    /// ✅️ One verification line: status as glyph and word, the title and the utilisation in percent.
    pub fn check_line(&self, check: &CheckResult) -> String {
        let utilisation = check.rated_utilisation().map_or_else(String::new, |ratio| format!(" · {} %", self.percent(ratio)));
        format!("{} · {}{utilisation}", status_word(check.status, self.locale), check.title.resolve(&self.locale))
    }

    /// 🏷️ The label of a stored choice in the language of the window.
    pub fn label(&self, choices: &[InputChoice], value: &str) -> String {
        let name = choices::label(choices, value);
        self.say(&name.en, &name.de)
    }

    /// 🏷️ The English or German name of a catalogue material, its id when the catalogue does not know it.
    pub fn material(&self, id: &str) -> String {
        self.label(choices::MATERIAL, id)
    }

    /// 🏷️ The English or German name of an element kind.
    pub fn kind(&self, kind: &str) -> String {
        self.label(choices::KIND, kind)
    }
}

/// 🪟️ The body of the signature window `body`, `None` when `body` is none of them.
pub fn render(editor: bool, body: &str, cx: &Cx<'_>, view: &ViewModel) -> Option<UiAssemblyResult<BuiltNode>> {
    let role = SIGNATURE.iter().map(|(role, ..)| *role).find(|role| blocks::body_key(VARIANT, !editor, role) == body)?;
    let tree = cx.document.to_value();
    let windows = TreeWindows::for_body(view, body);
    Some(match role {
        LAYER_STACK => windows::layer_stack::render(cx, &tree, body, &windows),
        MOISTURE => windows::moisture::render(cx, &tree, body, &windows),
        SOLAR_INPUT => windows::solar_input::render(cx, &tree, body, &windows),
        _ => windows::thermal_bridges::render(cx, &tree, body, &windows),
    })
}

/// 🪟️ Whether `body` is the body key of a signature window of the editor or the viewer.
pub fn is_signature_body(editor: bool, body: &str) -> bool {
    SIGNATURE.iter().any(|(role, ..)| blocks::body_key(VARIANT, !editor, role) == body)
}
//#endregion 🔖️Render

//#region 🪢️Mounts
#[path = "."]
pub mod windows {
    #[path = "🪟️windows/🧱️layer-stack/🦀️.rs"]
    pub mod layer_stack;
    #[path = "🪟️windows/💧️moisture/🦀️.rs"]
    pub mod moisture;
    #[path = "🪟️windows/☀️solar-input/🦀️.rs"]
    pub mod solar_input;
    #[path = "🪟️windows/🌉️thermal-bridges/🦀️.rs"]
    pub mod thermal_bridges;
}
//#endregion 🪢️Mounts

//#region 🧪️SelectionCases
#[cfg(test)]
#[path = "🧪️tests/🖱️selection-cases/🦀️.rs"]
pub mod selection_cases;
//#endregion 🧪️SelectionCases
