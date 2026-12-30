//! 🖐️ The handcrafted DIN V 18599 workspace shared by the editor and the viewer: the modes Zones (Zonen), Balance (Bilanz) and Systems (Anlagentechnik), the window tree of each mode and device class, and the four signature windows (zone tree with Nutzungsprofile, monthly balance bars Q_h/Q_c, system chain Erzeugung → Speicherung → Verteilung → Übergabe, energy flow Nutz- → End- → Primärenergie). The editor and the viewer mount this one file, so a window reads the same in both; the viewer passes `edit: false` and every row stays read-only.
//!
//! 🔗️ Spec: `GET-NORM-PLUGIN-WORKING-END-TO-END/handcrafted-norm-uis-2026-12-07.md`; building blocks: `semio_s_plugin_norm_app_surface::{Workspace, handcrafted_panels}`; edits go through the `setField`, `insertItem`, `removeItem` and `applyRemedy` commands of the editor.

use semio_plugin::plugin_app_close_prelude as ui;
use semio_plugin::{BuiltNode, HasBase, TreeWindows, Trigger, UiAssemblyResult, ViewModel};
use semio_s_artifact_norm_din18599_model::{Din18599Snapshot, ThermalZone};
use semio_s_plugin_norm_app_surface::blocks;
use semio_s_plugin_norm_app_surface::handcrafted_panels::{info_row, number_input_row};
use semio_s_plugin_norm_app_surface::{action_args_map, bind_on, control_row, norm_ui_label, pane_column, pane_row, pane_window, ui_error, ui_text, ui_value_text, Pane, Workspace, WorkspaceMode};
use semio_s_plugin_norm_compliance::CheckReport;
use semio_ui_locale::Locale;
use vocabulary::{num, t, Term};

//#region 🔖️Ids
pub const VARIANT: &str = "din18599";
pub const INTERACTION_DOMAIN: &str = "norm.din18599";
pub const EDITOR_CONTROLLER: &str = "s.norm-energy.din18599@1/*#editor";
pub const VIEWER_CONTROLLER: &str = "s.norm-energy.din18599@1/*#viewer";
pub const MODE_ZONES: &str = "zones";
pub const MODE_BALANCE: &str = "balance";
pub const MODE_SYSTEMS: &str = "systems";
pub const ZONE_TREE: &str = "zone-tree";
pub const MONTHLY_BALANCE: &str = "monthly-balance";
pub const SYSTEM_CHAIN: &str = "system-chain";
pub const ENERGY_FLOW: &str = "energy-flow";
const PROPERTIES: &str = "properties";
const OUTLINER: &str = "outliner";
const VIEWPORT: &str = "viewport";
const DIAGRAMS: &str = "diagrams";
const CHECKS: &str = "checks";

/// 🪟️ The signature windows with their title and icon, in mode order.
pub const SIGNATURE: [(&str, Term, &str); 4] = [
    (ZONE_TREE, ("Zone tree with usage profiles", "Zonenbaum mit Nutzungsprofilen"), "list-tree"),
    (MONTHLY_BALANCE, ("Monthly balance Q_h / Q_c", "Monatsbilanz Q_h / Q_c"), "chart-line"),
    (SYSTEM_CHAIN, ("System chain", "Anlagenkette"), "sliders"),
    (ENERGY_FLOW, ("Energy flow to primary energy", "Energiefluss zur Primärenergie"), "gauge"),
];

/// 🎛️ The controller the rows of the app dispatch through.
pub fn controller(editor: bool) -> &'static str {
    if editor { EDITOR_CONTROLLER } else { VIEWER_CONTROLLER }
}
//#endregion 🔖️Ids

//#region 🔖️Workspace
fn right(editor: bool, upper: &[&'static str]) -> Pane {
    let checks = pane_window(CHECKS);
    match blocks::tabs(!editor, upper) {
        Some(upper) => pane_column(vec![(1.0, upper), (1.0, checks)]),
        None => checks,
    }
}

fn mode(editor: bool, id: &'static str, label: Term, icon: &'static str, signature: &'static str, side: &[&'static str], shares: [f64; 3], upper: &[&'static str]) -> WorkspaceMode {
    let rest: Vec<&'static str> = side.iter().copied().chain([CHECKS]).collect();
    let all: Vec<&'static str> = std::iter::once(signature).chain(rest.iter().copied()).collect();
    WorkspaceMode::new(
        id,
        label.0,
        label.1,
        icon,
        &if id == MODE_SYSTEMS { vec![SYSTEM_CHAIN, ENERGY_FLOW] } else { vec![signature] },
        pane_row(vec![(shares[0], pane_window(signature)), (shares[1], pane_window(side[0])), (shares[2], right(editor, upper))]),
        pane_row(vec![(0.55, pane_window(signature)), (0.45, blocks::tabs(!editor, &rest).unwrap_or_else(|| pane_window(CHECKS)))]),
        blocks::tabs(!editor, &all).unwrap_or_else(|| pane_window(signature)),
    )
}

/// 🧭️ The workspace of the editor (`editor`) or of the read-only viewer: three modes in the order the standard works through them, zones first, then the balance of each zone, then the systems that cover it.
pub fn workspace(editor: bool) -> Workspace {
    Workspace {
        variant: VARIANT,
        modes: vec![
            mode(editor, MODE_ZONES, ("Zones", "Zonen"), "layers", ZONE_TREE, &[VIEWPORT, PROPERTIES, OUTLINER], [0.36, 0.36, 0.28], &[PROPERTIES, OUTLINER]),
            mode(editor, MODE_BALANCE, ("Balance", "Bilanz"), "chart-line", MONTHLY_BALANCE, &[DIAGRAMS, PROPERTIES], [0.42, 0.30, 0.28], &[PROPERTIES]),
            mode(editor, MODE_SYSTEMS, ("Systems", "Anlagentechnik"), "sliders", SYSTEM_CHAIN, &[ENERGY_FLOW, PROPERTIES], [0.32, 0.38, 0.30], &[PROPERTIES]),
        ],
    }
}
//#endregion 🔖️Workspace

//#region 🔖️Render
/// 🪟️ What every signature window reads: the document, its settled report, the locale and whether rows edit (`controller` is the editor's) or only show.
pub struct Ctx<'a> {
    pub document: &'a Din18599Snapshot,
    pub report: &'a CheckReport,
    pub locale: Locale,
    pub editor: bool,
    pub picked: &'a [String],
}

impl Ctx<'_> {
    /// 🎛️ The controller of the rows.
    pub fn controller(&self) -> &'static str {
        controller(self.editor)
    }

    /// 🗣️ A term in the locale of the window.
    pub fn t(&self, term: Term) -> String {
        t(term, self.locale)
    }

    /// 🔢️ A number in the decimal notation of the window.
    pub fn num(&self, value: f64, decimals: usize) -> String {
        num(value, decimals, self.locale)
    }

    /// 🗺️ The name of a zone in the locale of the window, the name in the other locale when it has none, its id when it has neither.
    pub fn zone_name(&self, zone: &ThermalZone) -> String {
        let (own, other) = if self.locale == Locale::De { (&zone.label_de, &zone.label_en) } else { (&zone.label_en, &zone.label_de) };
        [own, other].into_iter().find(|name| !name.is_empty()).unwrap_or(&zone.id).clone()
    }
}

/// 🧭️ The value path of a zone field: `zones[id=<zone>].<field>`.
pub fn zone_path(zone_id: &str, field: &str) -> String {
    format!("zones[id={zone_id}].{field}")
}

/// 🔢️ A number row: an input that writes `path` through `setField` in the editor, a read-only row in the viewer.
pub fn number_row(ctx: &Ctx<'_>, id: &str, label: &str, value: f64, path: &str, decimals: usize) -> UiAssemblyResult<BuiltNode> {
    if ctx.editor { number_input_row(ctx.controller(), id, label, value, path) } else { info_row(id, label, Some(ctx.num(value, decimals))) }
}

/// 🗂️ A choice row: a select that writes `path` through `setField` in the editor, a read-only row in the viewer.
pub fn choice_row(ctx: &Ctx<'_>, id: &str, label: &str, current: &str, choices: &[(&str, Term)], path: &str) -> UiAssemblyResult<BuiltNode> {
    let shown = vocabulary::choice_name(choices, current, ctx.locale);
    if !ctx.editor {
        return info_row(id, label, Some(shown));
    }
    let mut select = ui::select(ui_text(current)?).try_id(format!("{id}.select")).map_err(|_| ui_error("ui.node.id"))?;
    for (value, term) in choices {
        select = select.try_item(ui_text(value)?, norm_ui_label(ctx.t(*term))?).map_err(|_| ui_error("ui.select.item"))?;
    }
    let bound = bind_on(select, Trigger::Change, ctx.controller(), "setField", action_args_map(vec![("path", ui_value_text(path)?)])?)?.try_label(label).map_err(|_| ui_error("ui.node.label"))?;
    control_row(id, label, bound.into())
}

/// 🪟️ Whether `body` is the body key of a signature window of the editor or the viewer.
pub fn is_signature_body(editor: bool, body: &str) -> bool {
    SIGNATURE.iter().any(|(role, ..)| blocks::body_key(VARIANT, !editor, role) == body)
}

/// 🪟️ The body of the signature window `body`, `None` when `body` is none of them.
pub fn render(editor: bool, body: &str, ctx: &Ctx<'_>, view: &ViewModel) -> Option<UiAssemblyResult<BuiltNode>> {
    let role = SIGNATURE.iter().map(|(role, ..)| *role).find(|role| blocks::body_key(VARIANT, !editor, role) == body)?;
    let windows = TreeWindows::for_body(view, body);
    Some(match role {
        ZONE_TREE => windows::zone_tree::render(ctx, &windows),
        MONTHLY_BALANCE => windows::monthly_balance::render(ctx, body, &windows),
        SYSTEM_CHAIN => windows::system_chain::render(ctx, &windows),
        _ => windows::energy_flow::render(ctx, body, &windows),
    })
}
//#endregion 🔖️Render

//#region 🪢️Mounts
#[path = "🏷️vocabulary/🦀️.rs"]
pub mod vocabulary;
#[path = "."]
pub mod windows {
    #[path = "🪟️windows/🔥️energy-flow/🦀️.rs"]
    pub mod energy_flow;
    #[path = "🪟️windows/⚖️monthly-balance/🦀️.rs"]
    pub mod monthly_balance;
    #[path = "🪟️windows/⛓️system-chain/🦀️.rs"]
    pub mod system_chain;
    #[path = "🪟️windows/🗺️zone-tree/🦀️.rs"]
    pub mod zone_tree;
}
//#endregion 🪢️Mounts

//#region 🧪️SelectionCases
#[cfg(test)]
#[path = "🧪️tests/🖱️selection-cases/🦀️.rs"]
pub mod selection_cases;
//#endregion 🧪️SelectionCases
