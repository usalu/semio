//! 🖐️ EN 1995 handcrafted workspace, shared by the editor and the read-only viewer: the three modes of the timber workflow (members, connections, fire), their window trees per device class and the four signature windows. With a controller the signature rows edit through `setField`, `insertItem` and `removeItem`; without one (the viewer) the same rows read.
//!
//! 🔗️ Drawings: [`semio_s_artifact_norm_en1995_scene::handcrafted`]; building blocks: [`semio_s_plugin_norm_app_surface`] (`Workspace`, `render_signature_window`).

use semio_framework_value::ToValue;
use semio_plugin::{BuiltNode, TreeWindows, UiAssemblyResult};
use semio_s_artifact_norm_en1995_model::{Cutout, CutoutKind, En1995Snapshot, TimberConnection, TimberMember};
use semio_s_artifact_norm_en1995_scene::{diagrams, handcrafted};
use semio_s_plugin_norm_app_surface::diagrams2d::format_number;
use semio_s_plugin_norm_app_surface::{chrome, norm_ui_label, pane_column, pane_row, pane_tabs, pane_tabs_active, pane_window, pick_diagrams, render_signature_window, render_text, signature_choice_rows, signature_entity_of, signature_field_rows, signature_insert_row, signature_status_row, signature_table_row, blocks, ChoiceOption, ChoiceValue, NormFieldMetaFn, SignatureContext, SignatureEntry, SignatureSection, SignatureGroup, UnitSystem, Workspace, WorkspaceMode};
use semio_s_plugin_norm_compliance::CheckReport;
use semio_ui_locale::Locale;

//#region 🔖️Roles
pub const VARIANT: &str = "en1995";
pub const MODE_MEMBERS: &str = "members";
pub const MODE_CONNECTIONS: &str = "connections";
pub const MODE_FIRE: &str = "fire";
pub const ROLE_KMOD: &str = "kmod";
pub const ROLE_NOTCH: &str = "notch";
pub const ROLE_FASTENERS: &str = "fasteners";
pub const ROLE_CHARRING: &str = "charring";

/// 🪟️ The signature windows with their title and icon, in workspace order.
pub const SIGNATURE: [blocks::SignatureWindow<'static>; 4] = [
    (ROLE_KMOD, ("k_mod matrix", "k_mod-Matrix"), "table"),
    (ROLE_NOTCH, ("Notched member", "Ausgeklinktes Bauteil"), "square-split-horizontal"),
    (ROLE_FASTENERS, ("Fastener layout", "Verbindungsmittelbild"), "grid"),
    (ROLE_CHARRING, ("Charring depth", "Abbrandtiefe"), "flame"),
];
//#endregion 🔖️Roles

//#region 🔖️Workspace
/// 🖐️ The workspace of the editor (`viewer` false) or the viewer: members (notch and k_mod), connections (fastener layout) and fire (charring depth), each with its own window tree per device class. The viewer drops the outliner and the properties window.
pub fn workspace(viewer: bool) -> Workspace {
    let w = pane_window;
    let editor_only = |roles: &[&'static str]| -> Vec<&'static str> { roles.iter().copied().filter(|role| !viewer || !matches!(*role, "outliner" | "properties")).collect() };
    let members = if viewer {
        WorkspaceMode::new(MODE_MEMBERS, "Members", "Bauteile", "ruler", &[ROLE_NOTCH, ROLE_KMOD], pane_row(vec![(0.45, pane_column(vec![(0.6, w("viewport")), (0.4, w(ROLE_NOTCH))])), (0.55, pane_column(vec![(0.5, w(ROLE_KMOD)), (0.5, pane_tabs(&["checks", "diagrams"]))]))]), pane_row(vec![(0.5, pane_tabs(&[ROLE_NOTCH, "viewport", ROLE_KMOD])), (0.5, pane_tabs(&["checks", "diagrams"]))]), pane_tabs_active(&editor_only(&["notch", "kmod", "viewport", "checks", "diagrams"]), ROLE_NOTCH))
    } else {
        WorkspaceMode::new(
            MODE_MEMBERS,
            "Members",
            "Bauteile",
            "ruler",
            &[ROLE_NOTCH, ROLE_KMOD],
            pane_row(vec![(0.2, pane_column(vec![(0.45, w("outliner")), (0.55, w("properties"))])), (0.4, pane_column(vec![(0.55, w("viewport")), (0.45, w(ROLE_NOTCH))])), (0.4, pane_column(vec![(0.45, w(ROLE_KMOD)), (0.55, pane_tabs(&["checks", "diagrams"]))]))]),
            pane_row(vec![(0.5, pane_tabs(&[ROLE_NOTCH, "viewport", ROLE_KMOD])), (0.5, pane_tabs(&["properties", "checks", "diagrams", "outliner"]))]),
            pane_tabs_active(&["notch", "kmod", "viewport", "properties", "checks", "diagrams", "outliner"], ROLE_NOTCH),
        )
    };
    let connections = if viewer {
        WorkspaceMode::new(MODE_CONNECTIONS, "Connections", "Verbindungen", "link", &[ROLE_FASTENERS], pane_row(vec![(0.55, w(ROLE_FASTENERS)), (0.45, pane_column(vec![(0.5, w("viewport")), (0.5, pane_tabs(&["checks", "diagrams"]))]))]), pane_column(vec![(0.55, w(ROLE_FASTENERS)), (0.45, pane_tabs(&["viewport", "checks", "diagrams"]))]), pane_tabs_active(&["fasteners", "viewport", "checks", "diagrams"], ROLE_FASTENERS))
    } else {
        WorkspaceMode::new(
            MODE_CONNECTIONS,
            "Connections",
            "Verbindungen",
            "link",
            &[ROLE_FASTENERS],
            pane_row(vec![(0.5, w(ROLE_FASTENERS)), (0.25, pane_column(vec![(0.5, w("viewport")), (0.5, w("diagrams"))])), (0.25, pane_column(vec![(0.5, pane_tabs(&["properties", "outliner"])), (0.5, w("checks"))]))]),
            pane_column(vec![(0.5, w(ROLE_FASTENERS)), (0.5, pane_row(vec![(0.5, pane_tabs(&["viewport", "diagrams"])), (0.5, pane_tabs(&["properties", "checks", "outliner"]))]))]),
            pane_tabs_active(&["fasteners", "properties", "viewport", "checks", "diagrams", "outliner"], ROLE_FASTENERS),
        )
    };
    let fire = if viewer {
        WorkspaceMode::new(MODE_FIRE, "Fire", "Brand", "flame", &[ROLE_CHARRING], pane_column(vec![(0.6, pane_row(vec![(0.45, w(ROLE_CHARRING)), (0.55, w("diagrams"))])), (0.4, pane_row(vec![(0.5, w("viewport")), (0.5, w("checks"))]))]), pane_column(vec![(0.55, w(ROLE_CHARRING)), (0.45, pane_tabs(&["diagrams", "viewport", "checks"]))]), pane_tabs_active(&["charring", "diagrams", "viewport", "checks"], ROLE_CHARRING))
    } else {
        WorkspaceMode::new(
            MODE_FIRE,
            "Fire",
            "Brand",
            "flame",
            &[ROLE_CHARRING],
            pane_column(vec![(0.6, pane_row(vec![(0.3, pane_tabs(&["properties", "outliner"])), (0.3, w(ROLE_CHARRING)), (0.4, w("diagrams"))])), (0.4, pane_row(vec![(0.5, w("viewport")), (0.5, w("checks"))]))]),
            pane_row(vec![(0.5, pane_tabs(&[ROLE_CHARRING, "diagrams", "viewport"])), (0.5, pane_tabs(&["properties", "checks", "outliner"]))]),
            pane_tabs_active(&["charring", "diagrams", "properties", "viewport", "checks", "outliner"], ROLE_CHARRING),
        )
    };
    Workspace { variant: VARIANT, modes: vec![members, connections, fire] }
}
//#endregion 🔖️Workspace

//#region 🔖️Context
/// 🧭️ Everything one signature window reads: the document and its report, the ids the user selected, the controller (`None` in the viewer), the field meta of the standard, the locale and the tree windows of its body.
pub struct Ctx<'a> {
    pub document: &'a En1995Snapshot,
    pub report: &'a CheckReport,
    pub selected: &'a [String],
    pub controller: Option<&'static str>,
    pub meta_fn: Option<NormFieldMetaFn>,
    pub locale: Locale,
    pub windows: &'a TreeWindows<'a>,
}

fn selected_ids<'a>(ctx: &'a Ctx<'_>) -> impl Iterator<Item = &'a str> {
    ctx.selected.iter().map(|id| signature_entity_of(id))
}

/// 🪵️ The member the window shows: the selected member, else the member of a selected notch, else the first member.
pub fn pick_member<'a>(document: &'a En1995Snapshot, selected: &[String]) -> Option<&'a TimberMember> {
    let ids: Vec<&str> = selected.iter().map(|id| signature_entity_of(id)).collect();
    ids.iter()
        .find_map(|id| document.members.iter().find(|member| member.id == *id))
        .or_else(|| ids.iter().find_map(|id| document.cutouts.iter().find(|cutout| cutout.id == *id).and_then(|cutout| document.members.iter().find(|member| member.id == cutout.member_id))))
        .or_else(|| document.members.first())
}

/// 🔩️ The connection the window shows: the selected connection, else the connection of a selected fastener pattern, else the first connection.
pub fn pick_connection<'a>(document: &'a En1995Snapshot, selected: &[String]) -> Option<&'a TimberConnection> {
    let ids: Vec<&str> = selected.iter().map(|id| signature_entity_of(id)).collect();
    ids.iter()
        .find_map(|id| document.connections.iter().find(|connection| connection.id == *id))
        .or_else(|| ids.iter().find_map(|id| document.fasteners.iter().find(|pattern| pattern.id == *id).and_then(|pattern| document.connections.iter().find(|connection| connection.id == pattern.connection_id))))
        .or_else(|| document.connections.first())
}

fn signature_context<'a>(ctx: &Ctx<'a>, tree: &'a semio_framework_value::DslValue) -> SignatureContext<'a> {
    SignatureContext { tree, controller: ctx.controller, meta_fn: ctx.meta_fn, locale: ctx.locale, system: UnitSystem::Engineering, windows: ctx.windows }
}

fn empty(ctx: &Ctx<'_>, en: &str, de: &str) -> UiAssemblyResult<BuiltNode> {
    render_text(chrome(en, de, ctx.locale))
}

fn status_group(ctx: &Ctx<'_>, base: &str, entity: &str) -> UiAssemblyResult<SignatureGroup> {
    let rows = match semio_s_plugin_norm_app_surface::signature_worst_check(ctx.report, entity, "en1995.") {
        Some(check) => vec![signature_status_row(format!("{base}.status"), &chrome(&check.title.en, &check.title.de, ctx.locale), check.status, Some(check.utilization), ctx.locale)?],
        None => vec![semio_plugin::tree_item_desc(format!("{base}.status"), norm_ui_label(chrome("No check", "Kein Nachweis", ctx.locale))?, None)?],
    };
    Ok(SignatureGroup { key: format!("{base}.status-group"), title: chrome("Governing check", "Maßgebender Nachweis", ctx.locale), rows })
}

/// 🆔️ The first id `<prefix>-<n>` or `<prefix><n>` (as `prefix` is given) from `count + 1` on that none of `taken` uses, so a new row is never refused as a duplicate.
fn free_id<'i>(prefix: &str, count: usize, taken: impl Iterator<Item = &'i str>) -> String {
    let taken: std::collections::BTreeSet<&str> = taken.collect();
    (count + 1..).map(|n| format!("{prefix}{n}")).find(|id| !taken.contains(id.as_str())).unwrap_or_default()
}

/// ➕️ The last row of a list, which inserts a new entry; asked for only while the window edits.
fn insert_row(row: UiAssemblyResult<Option<BuiltNode>>) -> UiAssemblyResult<BuiltNode> {
    row?.ok_or_else(|| semio_s_plugin_norm_app_surface::ui_error("ui.node.child"))
}
//#endregion 🔖️Context

//#region 🔖️Kmod
const DURATIONS: [(&str, &str); 5] = [("Permanent (> 10 years)", "Ständig (> 10 Jahre)"), ("Long-term (6 months – 10 years)", "Lang (6 Monate – 10 Jahre)"), ("Medium-term (1 week – 6 months)", "Mittel (1 Woche – 6 Monate)"), ("Short-term (< 1 week)", "Kurz (< 1 Woche)"), ("Instantaneous", "Sehr kurz")];

/// 🧮️ The k_mod values of EN 1995-1-1 Table 3.1 as `[load-duration row][service class 1..3]`, read from the table twin of the member's k_mod diagram; missing cells are `None`.
pub fn kmod_matrix(table: &semio_s_plugin_norm_structural_scene::DataTable) -> Vec<[Option<f64>; 3]> {
    let classes = table.columns.first().map(|column| column.values.as_slice()).unwrap_or_default();
    (0..DURATIONS.len())
        .map(|row| {
            let at = classes.iter().position(|class| (*class - (row + 1) as f64).abs() < 1e-9);
            std::array::from_fn(|class| at.and_then(|at| table.columns.get(class + 1).and_then(|column| column.values.get(at)).copied()))
        })
        .collect()
}

/// 🪟️ The k_mod matrix window: service class × load duration (EN 1995-1-1, Table 3.1) with the member's service class and governing duration marked, the k_mod curves, a service-class picker and the load-duration class of every action of the member.
pub fn render_kmod(body: &str, ctx: &Ctx<'_>) -> UiAssemblyResult<BuiltNode> {
    let Some(member) = pick_member(ctx.document, ctx.selected) else { return empty(ctx, "No member in the document.", "Kein Bauteil im Dokument.") };
    let tree = ctx.document.to_value();
    let signature = signature_context(ctx, &tree);
    let drawn = pick_diagrams(&diagrams(ctx.document, ctx.report, Some(&member.id)), &["kmod:"]);
    let matrix = drawn.first().map(|diagram| kmod_matrix(&diagram.table_twin)).unwrap_or_default();
    let governing = drawn.first().and_then(|diagram| diagram.markers.first()).map(|marker| marker.at.x as usize).filter(|row| (1..=5).contains(row));
    let class = usize::from(member.service_class.clamp(1, 3)) - 1;
    let cell = |value: Option<f64>| value.map_or("–".to_owned(), |value| format_number(value, ctx.locale));
    let rows = matrix
        .iter()
        .enumerate()
        .map(|(row, values)| {
            let cells: Vec<String> = values.iter().enumerate().map(|(index, value)| format!("{} {}: {}", chrome("SC", "NKL", ctx.locale), index + 1, if index == class { format!("[{}]", cell(*value)) } else { cell(*value) })).collect();
            let label = format!("{}{}", chrome(DURATIONS[row].0, DURATIONS[row].1, ctx.locale), if governing == Some(row + 1) { format!(" ◀ {}", chrome("governing", "maßgebend", ctx.locale)) } else { String::new() });
            signature_table_row(format!("{body}.kmod.row-{row}"), &label, &cells)
        })
        .collect::<UiAssemblyResult<Vec<_>>>()?;
    let options: Vec<ChoiceOption> = (0..3)
        .map(|index| ChoiceOption { value: ChoiceValue::Text((index + 1).to_string()), en: format!("Service class {}", index + 1), de: format!("Nutzungsklasse {}", index + 1), detail: governing.and_then(|row| matrix.get(row - 1)).map(|values| format!("k_mod = {}", cell(values[index]))) })
        .collect();
    let class_rows = signature_choice_rows(body, &signature, &format!("members[id={}].serviceClass", member.id), &options, &ChoiceValue::Text(member.service_class.to_string()))?;
    let durations = SignatureSection::listed(format!("{body}.actions"), chrome("Load-duration class of the actions (2.3.1.2)", "Klasse der Lasteinwirkungsdauer der Einwirkungen (2.3.1.2)", ctx.locale), member.actions.len(), |at| {
        let action = &member.actions[at];
        SignatureEntry {
            id: format!("{body}.action.{}", action.id),
            title: chrome(&format!("Action {}", action.id), &format!("Einwirkung {}", action.id), ctx.locale),
            open: true,
            values: None,
            paths: vec![format!("members[id={}].actions[id={}].loadDuration", member.id, action.id)],
            remove: None,
        }
        .build(body, &signature)
    });
    let sections = vec![
        SignatureGroup { key: format!("{body}.matrix"), title: chrome("k_mod, EN 1995-1-1 Table 3.1 (service class in brackets)", "k_mod, EN 1995-1-1 Tabelle 3.1 (Nutzungsklasse in Klammern)", ctx.locale), rows }.into(),
        SignatureGroup { key: format!("{body}.class"), title: chrome("Service class of the member (3.1.3)", "Nutzungsklasse des Bauteils (3.1.3)", ctx.locale), rows: class_rows }.into(),
        durations,
        status_group(ctx, body, &member.id)?.into(),
    ];
    let alternative = match (governing.and_then(|row| matrix.get(row - 1)).and_then(|values| values[class]), governing) {
        (Some(value), Some(row)) => format!("{} {}: {} {}, {} {} → k_mod = {}.", chrome("Member", "Bauteil", ctx.locale), member.id, chrome("service class", "Nutzungsklasse", ctx.locale), member.service_class, chrome("governing load duration", "maßgebende Lasteinwirkungsdauer", ctx.locale), chrome(DURATIONS[row - 1].0, DURATIONS[row - 1].1, ctx.locale), format_number(value, ctx.locale)),
        _ => chrome("The matrix lists k_mod of five load-duration classes in rows and three service classes in columns.", "Die Matrix führt k_mod von fünf Klassen der Lasteinwirkungsdauer in Zeilen und drei Nutzungsklassen in Spalten.", ctx.locale),
    };
    render_signature_window(body, &chrome("k_mod matrix — service class × load duration", "k_mod-Matrix — Nutzungsklasse × Lasteinwirkungsdauer", ctx.locale), &alternative, sections, &drawn, ctx.controller, ctx.windows, ctx.locale)
}
//#endregion 🔖️Kmod

//#region 🔖️Notch
fn new_notch_json(member: &TimberMember, id: &str) -> String {
    format!("{{\"id\":\"{id}\",\"memberId\":\"{}\",\"kind\":\"notch\",\"face\":\"bottom\",\"distanceM\":0.0,\"lengthM\":0.1,\"depthM\":0.05,\"centreHeightM\":0.0,\"slope\":0.0,\"rods\":0,\"rodResistanceN\":0.0}}", member.id)
}

/// 🪟️ The notched-member window: the elevation with the end notch and the typed notches, the geometry rows of EN 1995-1-1 6.5.2 (depth, span, bearing, notch depth and distance) and a scrolling list of the typed notches and holes with insert and remove.
pub fn render_notch(body: &str, ctx: &Ctx<'_>) -> UiAssemblyResult<BuiltNode> {
    let Some(member) = pick_member(ctx.document, ctx.selected) else { return empty(ctx, "No member in the document.", "Kein Bauteil im Dokument.") };
    let tree = ctx.document.to_value();
    let signature = signature_context(ctx, &tree);
    let drawing = handcrafted::notch_elevation(ctx.document, member);
    let notches: Vec<(usize, &Cutout)> = ctx.document.cutouts.iter().enumerate().filter(|(_, cutout)| cutout.member_id == member.id).collect();
    let next = free_id("notch-", notches.len(), ctx.document.cutouts.iter().map(|cutout| cutout.id.as_str()));
    let listed = SignatureSection::listed(format!("{body}.notches"), chrome("Notches and holes (5.2, 6.5)", "Ausklinkungen und Löcher (5.2, 6.5)", ctx.locale), notches.len() + usize::from(ctx.controller.is_some()), |at| {
        let Some((index, cutout)) = notches.get(at) else {
            return insert_row(signature_insert_row(body, &signature, "cutouts", ctx.document.cutouts.len(), &new_notch_json(member, &next), "Add a notch", "Ausklinkung hinzufügen"));
        };
        let ((en, de), remove) = if cutout.kind == CutoutKind::Hole { (("Hole", "Loch"), ("Remove the hole", "Loch entfernen")) } else { (("Notch", "Ausklinkung"), ("Remove the notch", "Ausklinkung entfernen")) };
        SignatureEntry {
            id: format!("{body}.notch.{}", cutout.id),
            title: chrome(&format!("{en} {}", cutout.id), &format!("{de} {}", cutout.id), ctx.locale),
            open: at == 0,
            values: None,
            paths: blocks::paths(&cutout.id, "cutouts", &["kind", "face", "distanceM", "lengthM", "depthM"]),
            remove: Some(("cutouts", *index, remove)),
        }
        .build(body, &signature)
    });
    let sections = vec![
        SignatureGroup { key: format!("{body}.geometry"), title: chrome("Member and end notch (6.5.2)", "Bauteil und Endausklinkung (6.5.2)", ctx.locale), rows: signature_field_rows(body, &signature, &blocks::paths(&member.id, "members", &["hM", "spanM", "bearingLengthM", "notchDepthM", "notchDistanceM"]))? }.into(),
        listed,
        status_group(ctx, body, &member.id)?.into(),
    ];
    let alternative = format!("{} {}: h = {:.0} mm, {} {:.0} mm, h_ef = {:.0} mm.", chrome("Member", "Bauteil", ctx.locale), member.id, member.h_m * 1000.0, chrome("notch depth", "Ausklinkungstiefe", ctx.locale), member.notch_depth_m * 1000.0, (member.h_m - member.notch_depth_m) * 1000.0);
    render_signature_window(body, &chrome("Member with end notch — EN 1995-1-1, 6.5.2", "Bauteil mit Endausklinkung — EN 1995-1-1, 6.5.2", ctx.locale), &alternative, sections, &[drawing], ctx.controller, ctx.windows, ctx.locale)
}
//#endregion 🔖️Notch

//#region 🔖️Fasteners
/// 🪟️ The dowel and nail connection window: the plan of the fastener layout with a₁, a₂, a₃,t, a₄,t, the typed rows of the connection (type, diameter, number, rows, distances, shear planes) in the order of Section 8, the required against provided spacings and the explicit positions of the pattern with insert and remove.
pub fn render_fasteners(body: &str, ctx: &Ctx<'_>) -> UiAssemblyResult<BuiltNode> {
    let Some(connection) = pick_connection(ctx.document, ctx.selected) else { return empty(ctx, "No connection in the document.", "Keine Verbindung im Dokument.") };
    let tree = ctx.document.to_value();
    let signature = signature_context(ctx, &tree);
    let plan = handcrafted::fastener_plan(ctx.document, connection);
    let spacing = pick_diagrams(&diagrams(ctx.document, ctx.report, Some(&connection.id)), &["spacing:"]);
    let pattern = ctx.document.fasteners.iter().find(|pattern| pattern.connection_id == connection.id);
    let positions = pattern.map(|pattern| pattern.positions.as_slice()).unwrap_or_default();
    let list = pattern.map(|pattern| format!("fasteners[id={}].positions", pattern.id)).unwrap_or_default();
    let next = free_id("p", positions.len(), positions.iter().map(|position| position.id.as_str()));
    let listed = SignatureSection::listed(format!("{body}.positions"), chrome("Explicit fastener positions (8.3)", "Explizite Verbindungsmittellagen (8.3)", ctx.locale), positions.len() + usize::from(ctx.controller.is_some() && pattern.is_some()), |at| {
        let Some(position) = positions.get(at) else {
            return insert_row(signature_insert_row(body, &signature, &list, positions.len(), &format!("{{\"id\":\"{next}\",\"xM\":0.1,\"yM\":0.05}}"), "Add a fastener position", "Verbindungsmittellage hinzufügen"));
        };
        SignatureEntry {
            id: format!("{body}.position.{}", position.id),
            title: chrome(&format!("Position {}", position.id), &format!("Lage {}", position.id), ctx.locale),
            open: at == 0,
            values: None,
            paths: ["xM", "yM"].map(|field| format!("{list}[id={}].{field}", position.id)).to_vec(),
            remove: Some((list.as_str(), at, ("Remove the position", "Lage entfernen"))),
        }
        .build(body, &signature)
    });
    let sections = vec![
        SignatureGroup { key: format!("{body}.connection"), title: chrome("Fasteners and distances (8.1, 8.3)", "Verbindungsmittel und Abstände (8.1, 8.3)", ctx.locale), rows: signature_field_rows(body, &signature, &blocks::paths(&connection.id, "connections", &["fastenerType", "diameterM", "number", "rows", "shearPlanes", "spacingM", "endDistanceM", "edgeDistanceM", "t1M", "t2M"]))? }.into(),
        listed,
        status_group(ctx, body, &connection.id)?.into(),
    ];
    let partial = handcrafted::partial_plan(ctx.document, connection);
    let (points, a1, _, a3, a4) = handcrafted::fastener_points(ctx.document, connection);
    let alternative = format!("{} {}: {} {} Ø {} mm, a₁ = {a1:.0} mm, a₃,t = {a3:.0} mm, a₄,t = {a4:.0} mm.{}", chrome("Connection", "Verbindung", ctx.locale), connection.id, points.len(), chrome("fasteners", "Verbindungsmittel", ctx.locale), chrome(&format!("{:.1}", connection.diameter_m * 1000.0), &semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", connection.diameter_m * 1000.0)), ctx.locale), chrome(&partial.0, &partial.1, ctx.locale));
    let drawings: Vec<_> = std::iter::once(plan).chain(spacing).collect();
    render_signature_window(body, &chrome("Fastener layout — EN 1995-1-1, Section 8", "Anordnung der Verbindungsmittel — EN 1995-1-1, Abschnitt 8", ctx.locale), &alternative, sections, &drawings, ctx.controller, ctx.windows, ctx.locale)
}
//#endregion 🔖️Fasteners

//#region 🔖️Charring
/// 🪟️ The charring-depth window: the charred cross-section after the fire duration, the char depth over the duration with its draggable marker, and the typed rows of the fire design (duration, section, strength class) in the order of EN 1995-1-2.
pub fn render_charring(body: &str, ctx: &Ctx<'_>) -> UiAssemblyResult<BuiltNode> {
    let Some(member) = pick_member(ctx.document, ctx.selected) else { return empty(ctx, "No member in the document.", "Kein Bauteil im Dokument.") };
    let tree = ctx.document.to_value();
    let signature = signature_context(ctx, &tree);
    let section = handcrafted::char_section(ctx.document, member);
    let curve = pick_diagrams(&diagrams(ctx.document, ctx.report, Some(&member.id)), &["fire:"]);
    let drawings: Vec<_> = section.into_iter().chain(curve).collect();
    let groups = vec![
        SignatureGroup { key: format!("{body}.design"), title: chrome("Fire design (EN 1995-1-2, 4.2)", "Brandbemessung (EN 1995-1-2, 4.2)", ctx.locale), rows: signature_field_rows(body, &signature, &blocks::paths(&member.id, "members", &["fireDurationS", "bM", "hM", "strengthClass"]))? },
        status_group(ctx, body, &member.id)?,
    ];
    let duration = if member.fire_duration_s > 0.0 { format!("{} {:.0} min.", chrome("fire duration", "Branddauer", ctx.locale), member.fire_duration_s / 60.0) } else { chrome("no fire duration is entered, so nothing chars and no fire check runs.", "keine Branddauer eingegeben, daher kein Abbrand und kein Brandnachweis.", ctx.locale) };
    let alternative = format!("{} {}: {duration}", chrome("Member", "Bauteil", ctx.locale), member.id);
    render_signature_window(body, &chrome("Charring depth — EN 1995-1-2", "Abbrandtiefe — EN 1995-1-2", ctx.locale), &alternative, groups, &drawings, ctx.controller, ctx.windows, ctx.locale)
}
//#endregion 🔖️Charring

/// 🪟️ The body of a signature role, `None` for a role that is no signature window.
pub fn render(role: &str, body: &str, ctx: &Ctx<'_>) -> Option<UiAssemblyResult<BuiltNode>> {
    match role {
        ROLE_KMOD => Some(render_kmod(body, ctx)),
        ROLE_NOTCH => Some(render_notch(body, ctx)),
        ROLE_FASTENERS => Some(render_fasteners(body, ctx)),
        ROLE_CHARRING => Some(render_charring(body, ctx)),
        _ => None,
    }
}

/// 🔎️ The role a body key of this app belongs to.
pub fn role_of_body(viewer: bool, body: &str) -> Option<&'static str> {
    [ROLE_KMOD, ROLE_NOTCH, ROLE_FASTENERS, ROLE_CHARRING].into_iter().find(|role| blocks::body_key(VARIANT, viewer, role) == body)
}

//#region 🧪️SelectionCases
#[cfg(test)]
#[path = "🧪️tests/🖱️selection-cases/🦀️.rs"]
pub mod selection_cases;
//#endregion 🧪️SelectionCases
