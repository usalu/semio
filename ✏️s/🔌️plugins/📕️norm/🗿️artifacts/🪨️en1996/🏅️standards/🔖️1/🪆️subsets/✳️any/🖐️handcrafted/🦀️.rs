//! 🖐️ EN 1996 handcrafted workspace, shared by the editor and the read-only viewer: the three modes of the masonry workflow (walls, concentrated loads, lateral loads), their window trees per device class and the four signature windows. With a controller the signature rows edit through `setField`, `insertItem` and `removeItem`; without one (the viewer) the same rows read.
//!
//! 🔗️ Drawings: [`semio_s_artifact_norm_en1996_scene::handcrafted`]; building blocks: [`semio_s_plugin_norm_app_surface`] (`Workspace`, `render_signature_window`).

use semio_framework_value::ToValue;
use semio_plugin::{BuiltNode, TreeWindows, UiAssemblyResult};
use semio_s_artifact_norm_en1996_model::{En1996Snapshot, MasonryWall, WallLoadCase};
use semio_s_artifact_norm_en1996_scene::handcrafted;
pub use semio_s_artifact_norm_en1996_scene::pick_load_case;
use semio_s_artifact_norm_en1996_scene_diagrams::diagrams;
use semio_s_plugin_norm_app_surface::{chrome, norm_ui_label, pane_column, pane_row, pane_tabs, pane_tabs_active, pane_window, pick_diagrams, render_signature_window, render_text, signature_entity_of, signature_field_rows, signature_insert_row, signature_status_row, signature_table_row, ui_error, blocks, NormFieldMetaFn, SignatureContext, SignatureEntry, SignatureGroup, SignatureSection, UnitSystem, Workspace, WorkspaceMode};
use semio_s_plugin_norm_app_surface::handcrafted_panels::number_text;
use semio_s_plugin_norm_compliance::CheckReport;
use semio_ui_locale::Locale;

//#region 🔖️Roles
pub const VARIANT: &str = "en1996";
pub const MODE_WALLS: &str = "walls";
pub const MODE_CONCENTRATED: &str = "concentrated";
pub const MODE_LATERAL: &str = "lateral";
pub const ROLE_ELEVATION: &str = "elevation";
pub const ROLE_ECCENTRICITY: &str = "eccentricity";
pub const ROLE_REDUCTION: &str = "reduction";
pub const ROLE_LATERAL: &str = "lateral";

/// 🪟️ The signature windows with their title and icon, in workspace order.
pub const SIGNATURE: [blocks::SignatureWindow<'static>; 4] = [
    (ROLE_ELEVATION, ("Wall elevation", "Wandansicht"), "panel-top"),
    (ROLE_REDUCTION, ("Reduction factor Φ", "Abminderungsfaktor Φ"), "trending-down"),
    (ROLE_ECCENTRICITY, ("Eccentricity", "Ausmitte"), "move-horizontal"),
    (ROLE_LATERAL, ("Lateral loads", "Horizontallasten"), "wind"),
];
//#endregion 🔖️Roles

//#region 🔖️Workspace
/// 🖐️ The workspace of the editor (`viewer` false) or the viewer: walls (elevation, Φ), concentrated loads (eccentricity at top, middle and bottom) and lateral loads, each with its own window tree per device class. The viewer drops the outliner and the properties window.
pub fn workspace(viewer: bool) -> Workspace {
    let w = pane_window;
    let walls = if viewer {
        WorkspaceMode::new(MODE_WALLS, "Walls", "Wände", "brick-wall", &[ROLE_ELEVATION, ROLE_REDUCTION], pane_row(vec![(0.5, pane_column(vec![(0.55, w(ROLE_ELEVATION)), (0.45, w(ROLE_REDUCTION))])), (0.5, pane_column(vec![(0.5, w("viewport")), (0.5, pane_tabs(&["checks", "diagrams"]))]))]), pane_row(vec![(0.5, pane_tabs(&[ROLE_ELEVATION, ROLE_REDUCTION, "viewport"])), (0.5, pane_tabs(&["checks", "diagrams"]))]), pane_tabs_active(&["elevation", "reduction", "viewport", "checks", "diagrams"], ROLE_ELEVATION))
    } else {
        WorkspaceMode::new(
            MODE_WALLS,
            "Walls",
            "Wände",
            "brick-wall",
            &[ROLE_ELEVATION, ROLE_REDUCTION],
            pane_row(vec![(0.18, pane_column(vec![(0.45, w("outliner")), (0.55, w("properties"))])), (0.42, pane_column(vec![(0.55, w(ROLE_ELEVATION)), (0.45, w(ROLE_REDUCTION))])), (0.4, pane_column(vec![(0.5, w("viewport")), (0.5, pane_tabs(&["checks", "diagrams"]))]))]),
            pane_row(vec![(0.5, pane_tabs(&[ROLE_ELEVATION, ROLE_REDUCTION, "viewport"])), (0.5, pane_tabs(&["properties", "checks", "diagrams", "outliner"]))]),
            pane_tabs_active(&["elevation", "reduction", "viewport", "properties", "checks", "diagrams", "outliner"], ROLE_ELEVATION),
        )
    };
    let concentrated = if viewer {
        WorkspaceMode::new(MODE_CONCENTRATED, "Concentrated loads", "Einzellasten", "arrow-down-to-line", &[ROLE_ECCENTRICITY], pane_row(vec![(0.55, w(ROLE_ECCENTRICITY)), (0.45, pane_column(vec![(0.5, w("viewport")), (0.5, pane_tabs(&["checks", "diagrams"]))]))]), pane_column(vec![(0.55, w(ROLE_ECCENTRICITY)), (0.45, pane_tabs(&["viewport", "checks", "diagrams"]))]), pane_tabs_active(&["eccentricity", "viewport", "checks", "diagrams"], ROLE_ECCENTRICITY))
    } else {
        WorkspaceMode::new(
            MODE_CONCENTRATED,
            "Concentrated loads",
            "Einzellasten",
            "arrow-down-to-line",
            &[ROLE_ECCENTRICITY],
            pane_row(vec![(0.45, w(ROLE_ECCENTRICITY)), (0.25, pane_column(vec![(0.5, w("viewport")), (0.5, w("diagrams"))])), (0.3, pane_column(vec![(0.5, pane_tabs(&["properties", "outliner"])), (0.5, w("checks"))]))]),
            pane_column(vec![(0.55, w(ROLE_ECCENTRICITY)), (0.45, pane_row(vec![(0.5, pane_tabs(&["viewport", "diagrams"])), (0.5, pane_tabs(&["properties", "checks", "outliner"]))]))]),
            pane_tabs_active(&["eccentricity", "properties", "viewport", "checks", "diagrams", "outliner"], ROLE_ECCENTRICITY),
        )
    };
    let lateral = if viewer {
        WorkspaceMode::new(MODE_LATERAL, "Lateral loads", "Horizontallasten", "wind", &[ROLE_LATERAL], pane_column(vec![(0.6, pane_row(vec![(0.5, w(ROLE_LATERAL)), (0.5, w("diagrams"))])), (0.4, pane_row(vec![(0.5, w("viewport")), (0.5, w("checks"))]))]), pane_column(vec![(0.55, w(ROLE_LATERAL)), (0.45, pane_tabs(&["diagrams", "viewport", "checks"]))]), pane_tabs_active(&["lateral", "diagrams", "viewport", "checks"], ROLE_LATERAL))
    } else {
        WorkspaceMode::new(
            MODE_LATERAL,
            "Lateral loads",
            "Horizontallasten",
            "wind",
            &[ROLE_LATERAL],
            pane_column(vec![(0.6, pane_row(vec![(0.3, pane_tabs(&["properties", "outliner"])), (0.35, w(ROLE_LATERAL)), (0.35, w("diagrams"))])), (0.4, pane_row(vec![(0.5, w("viewport")), (0.5, w("checks"))]))]),
            pane_row(vec![(0.5, pane_tabs(&[ROLE_LATERAL, "diagrams", "viewport"])), (0.5, pane_tabs(&["properties", "checks", "outliner"]))]),
            pane_tabs_active(&["lateral", "diagrams", "properties", "viewport", "checks", "outliner"], ROLE_LATERAL),
        )
    };
    Workspace { variant: VARIANT, modes: vec![walls, concentrated, lateral] }
}
//#endregion 🔖️Workspace

//#region 🔖️Context
/// 🧭️ Everything one signature window reads: the document and its report, the ids the user selected, the controller (`None` in the viewer), the field meta of the standard, the locale and the tree windows of its body.
pub struct Ctx<'a> {
    pub document: &'a En1996Snapshot,
    pub report: &'a CheckReport,
    pub selected: &'a [String],
    pub controller: Option<&'static str>,
    pub meta_fn: Option<NormFieldMetaFn>,
    pub locale: Locale,
    pub windows: &'a TreeWindows<'a>,
}

/// 🧱️ The wall the window shows: the selected wall, else the wall of a selected opening or concentrated load, else the first wall.
pub fn pick_wall<'a>(document: &'a En1996Snapshot, selected: &[String]) -> Option<&'a MasonryWall> {
    let ids: Vec<&str> = selected.iter().map(|id| signature_entity_of(id)).collect();
    ids.iter()
        .find_map(|id| document.walls.iter().find(|wall| wall.id == *id))
        .or_else(|| {
            ids.iter().find_map(|id| {
                document.walls.iter().find(|wall| wall.openings.iter().any(|opening| opening.id == *id) || wall.load_cases.iter().any(|case| case.id == *id || case.concentrated.iter().any(|load| load.id == *id)))
            })
        })
        .or_else(|| document.walls.first())
}

/// 🆕️ The first id `prefix1`, `prefix2`, … that no entry of the document carries, so a new row never repeats the id of a remaining one.
fn free_id<'a>(prefix: &str, taken: impl Iterator<Item = &'a str>) -> String {
    let taken: std::collections::BTreeSet<&str> = taken.collect();
    (1..).map(|n| format!("{prefix}{n}")).find(|id| !taken.contains(id.as_str())).unwrap_or_default()
}

/// 🏷️ The wall as the user named it, its id while it has no name in this language.
fn wall_name(wall: &MasonryWall, locale: Locale) -> String {
    let name = chrome(&wall.label_en, &wall.label_de, locale);
    if name.trim().is_empty() { wall.id.clone() } else { name }
}

/// 🔢️ Which load case of how many the rows belong to, in the language of the window.
pub fn load_case_text(wall: &MasonryWall, picked: Option<(usize, &WallLoadCase)>, locale: Locale) -> String {
    let text = semio_s_artifact_norm_en1996_scene::load_case_text(wall, picked);
    chrome(&text.en, &text.de, locale)
}

fn signature_context<'a>(ctx: &Ctx<'a>, tree: &'a semio_framework_value::DslValue) -> SignatureContext<'a> {
    SignatureContext { tree, controller: ctx.controller, meta_fn: ctx.meta_fn, locale: ctx.locale, system: UnitSystem::Engineering, windows: ctx.windows }
}

fn empty(ctx: &Ctx<'_>) -> UiAssemblyResult<BuiltNode> {
    render_text(chrome("No wall in the document.", "Keine Wand im Dokument.", ctx.locale))
}

fn status_group(ctx: &Ctx<'_>, base: &str, entity: &str) -> UiAssemblyResult<SignatureGroup> {
    let rows = match semio_s_plugin_norm_app_surface::signature_worst_check(ctx.report, entity, "en1996.") {
        Some(check) => vec![signature_status_row(format!("{base}.status"), &chrome(&check.title.en, &check.title.de, ctx.locale), check.status, Some(check.utilization), ctx.locale)?],
        None => vec![semio_plugin::tree_item_desc(format!("{base}.status"), norm_ui_label(chrome("No check", "Kein Nachweis", ctx.locale))?, None)?],
    };
    Ok(SignatureGroup { key: format!("{base}.status-group"), title: chrome("Governing check", "Maßgebender Nachweis", ctx.locale), rows })
}

/// 📜️ A document list shown entry by entry: its path and ids, the fields of one entry and the wording of its rows.
struct EntryList<'r> {
    key: String,
    title: String,
    path: String,
    ids: Vec<&'r str>,
    entry: &'static str,
    name: (&'static str, &'static str),
    fields: &'static [&'static str],
    new_row: String,
    add: (&'static str, &'static str),
    remove: (&'static str, &'static str),
}

/// 📜️ The scrolling section of `list`: one disclosure per entry, the first one open, and the insert row after the last while the window edits, so every entry stays reachable however long the list is.
fn entry_list<'r>(body: &'r str, signature: SignatureContext<'r>, locale: Locale, list: EntryList<'r>) -> SignatureSection<'r> {
    let EntryList { key, title, path, ids, entry, name, fields, new_row, add, remove } = list;
    let total = ids.len() + usize::from(signature.controller.is_some());
    SignatureSection::listed(key, title, total, move |index| {
        let Some(id) = ids.get(index) else { return signature_insert_row(body, &signature, &path, ids.len(), &new_row, add.0, add.1)?.ok_or_else(|| ui_error("ui.node.child")) };
        SignatureEntry {
            id: format!("{body}.{entry}.{id}"),
            title: format!("{} {id}", chrome(name.0, name.1, locale)),
            open: index == 0,
            values: None,
            paths: fields.iter().map(|field| format!("{path}[id={id}].{field}")).collect(),
            remove: Some((path.as_str(), index, remove)),
        }
        .build(body, &signature)
    })
}

fn stations(ctx: &Ctx<'_>, base: &str, key: &str, symbols: [&str; 3], values: &[f64]) -> UiAssemblyResult<Vec<BuiltNode>> {
    [("Top", "Kopf"), ("Middle", "Mitte"), ("Bottom", "Fuß")]
        .iter()
        .enumerate()
        .filter_map(|(index, (en, de))| values.get(index).map(|value| signature_table_row(format!("{base}.{key}.{index}"), &format!("{} {}", chrome(en, de, ctx.locale), symbols[index]), &[number_text(*value, ctx.locale)])))
        .collect()
}

fn column_values<'a>(diagram: &'a semio_s_plugin_norm_structural_scene::Diagram2d, en_prefix: &str) -> &'a [f64] {
    diagram.table_twin.columns.iter().find(|column| column.header.en.starts_with(en_prefix)).map(|column| column.values.as_slice()).unwrap_or_default()
}
//#endregion 🔖️Context

/// 📏️ A length with two decimals in the notation of `locale`.
fn metres(value: f64, locale: Locale) -> String {
    let text = format!("{value:.2}");
    if locale == Locale::De { semio_s_plugin_norm_compliance::german_number(text) } else { text }
}

//#region 🔖️Elevation
fn new_opening_json(document: &En1996Snapshot) -> String {
    let id = free_id("o", document.walls.iter().flat_map(|wall| &wall.openings).map(|opening| opening.id.as_str()));
    format!("{{\"id\":\"{id}\",\"widthM\":0.9,\"heightM\":2.1,\"sillHeightM\":0.0,\"positionM\":0.5}}")
}

/// 🪟️ The wall panel window: the elevation with openings and supports, the geometry rows of EN 1996-1-1 5.5.1.2 (length, height, thickness, held sides, bearing depth) and one row group per opening with insert and remove.
pub fn render_elevation(body: &str, ctx: &Ctx<'_>) -> UiAssemblyResult<BuiltNode> {
    let Some(wall) = pick_wall(ctx.document, ctx.selected) else { return empty(ctx) };
    let tree = ctx.document.to_value();
    let signature = signature_context(ctx, &tree);
    let drawing = handcrafted::wall_elevation(ctx.document, wall);
    let openings = entry_list(body, signature, ctx.locale, EntryList {
        key: format!("{body}.openings"),
        title: chrome("Openings (5.5.1.2, 8.1.2)", "Öffnungen (5.5.1.2, 8.1.2)", ctx.locale),
        path: format!("walls[id={}].openings", wall.id),
        ids: wall.openings.iter().map(|opening| opening.id.as_str()).collect(),
        entry: "opening",
        name: ("Opening", "Öffnung"),
        fields: &["widthM", "heightM", "sillHeightM", "positionM"],
        new_row: new_opening_json(ctx.document),
        add: ("Add an opening", "Öffnung hinzufügen"),
        remove: ("Remove the opening", "Öffnung entfernen"),
    });
    let groups = vec![
        SignatureGroup { key: format!("{body}.geometry"), title: chrome("Wall and supports (5.5.1.2)", "Wand und Auflager (5.5.1.2)", ctx.locale), rows: signature_field_rows(body, &signature, &blocks::paths(&wall.id, "walls", &["lengthM", "heightM", "thicknessM", "supportSides", "slabBearingDepthM"]))? }.into(),
        openings,
        status_group(ctx, body, &wall.id)?.into(),
    ];
    let alternative = format!("{}: {} m × {} m, t = {:.0} mm, {} {}, {} {}.", wall_name(wall, ctx.locale), metres(wall.length_m, ctx.locale), metres(wall.height_m, ctx.locale), wall.thickness_m * 1000.0, wall.support_sides, chrome("held sides", "gehaltene Seiten", ctx.locale), wall.openings.len(), if wall.openings.len() == 1 { chrome("opening", "Öffnung", ctx.locale) } else { chrome("openings", "Öffnungen", ctx.locale) });
    render_signature_window(body, &chrome("Wall panel — openings and supports", "Wandtafel — Öffnungen und Auflager", ctx.locale), &alternative, groups, &[drawing], ctx.controller, ctx.windows, ctx.locale)
}
//#endregion 🔖️Elevation

//#region 🔖️Reduction
/// 🪟️ The slenderness reduction window: Φ at the top, middle and bottom of the wall (Φ_i = 1 − 2e/t, Φ_m of Annex G) as table rows, the Φ curve over the height and Φ_m over the slenderness, with the typed rows of height, thickness, held sides and Φ∞.
pub fn render_reduction(body: &str, ctx: &Ctx<'_>) -> UiAssemblyResult<BuiltNode> {
    let Some(wall) = pick_wall(ctx.document, ctx.selected) else { return empty(ctx) };
    let tree = ctx.document.to_value();
    let signature = signature_context(ctx, &tree);
    let drawn = pick_diagrams(&diagrams(ctx.document, ctx.report, Some(&wall.id)), &["phi:", "slenderness:"]);
    let phi = drawn.iter().find(|diagram| diagram.id.starts_with("phi:")).map(|diagram| column_values(diagram, "Reduction factor").to_vec()).unwrap_or_default();
    let groups = vec![
        SignatureGroup { key: format!("{body}.phi"), title: chrome("Φ at top, middle and bottom (6.1.2.2)", "Φ an Kopf, Mitte und Fuß (6.1.2.2)", ctx.locale), rows: stations(ctx, body, "phi", ["Φ_i", "Φ_m", "Φ_i"], &phi)? },
        SignatureGroup { key: format!("{body}.slenderness"), title: chrome("Slenderness h_ef/t_ef (5.5.1.2)", "Schlankheit h_ef/t_ef (5.5.1.2)", ctx.locale), rows: signature_field_rows(body, &signature, &blocks::paths(&wall.id, "walls", &["heightM", "thicknessM", "supportSides", "phiInfinity"]))? },
        status_group(ctx, body, &wall.id)?,
    ];
    let alternative = match phi.as_slice() {
        [top, middle, bottom] => format!("{}: Φ {} {}, {} {}, {} {}.", wall_name(wall, ctx.locale), chrome("top", "Kopf", ctx.locale), number_text(*top, ctx.locale), chrome("middle", "Mitte", ctx.locale), number_text(*middle, ctx.locale), chrome("bottom", "Fuß", ctx.locale), number_text(*bottom, ctx.locale)),
        _ => chrome("Φ is not available for this wall.", "Φ ist für diese Wand nicht verfügbar.", ctx.locale),
    };
    render_signature_window(body, &chrome("Slenderness reduction factor Φ", "Schlankheitsabminderung Φ", ctx.locale), &alternative, groups, &drawn, ctx.controller, ctx.windows, ctx.locale)
}
//#endregion 🔖️Reduction

//#region 🔖️Eccentricity
fn new_load_json(document: &En1996Snapshot) -> String {
    let id = free_id("c", document.walls.iter().flat_map(|wall| &wall.load_cases).flat_map(|case| &case.concentrated).map(|load| load.id.as_str()));
    format!("{{\"id\":\"{id}\",\"forceN\":50000.0,\"bearingAreaM2\":0.0,\"bearingLengthM\":0.2,\"distanceA1M\":0.5,\"positionM\":0.5,\"action\":\"Permanent\"}}")
}

/// 🪟️ The eccentricity window: e at the top, middle (e_mk with initial, wind and creep parts) and bottom of the wall as table rows and the e(z) curve with its limits 0.05 t and 0.2 t, the declared eccentricities and the concentrated loads of the selected, else the first load case, named with its number, with insert and remove.
pub fn render_eccentricity(body: &str, ctx: &Ctx<'_>) -> UiAssemblyResult<BuiltNode> {
    let Some(wall) = pick_wall(ctx.document, ctx.selected) else { return empty(ctx) };
    let tree = ctx.document.to_value();
    let signature = signature_context(ctx, &tree);
    let drawn = pick_diagrams(&diagrams(ctx.document, ctx.report, Some(&wall.id)), &["ecc:"]);
    let ecc = drawn.first().map(|diagram| column_values(diagram, "Eccentricity").to_vec()).unwrap_or_default();
    let picked = pick_load_case(wall, ctx.selected);
    let case_text = load_case_text(wall, picked, ctx.locale);
    let (key, title) = (format!("{body}.loads"), format!("{} – {case_text}", chrome("Concentrated loads (6.1.3)", "Einzellasten (6.1.3)", ctx.locale)));
    let loads = match picked {
        Some((_, case)) => entry_list(body, signature, ctx.locale, EntryList {
            key,
            title,
            path: format!("walls[id={}].loadCases[id={}].concentrated", wall.id, case.id),
            ids: case.concentrated.iter().map(|load| load.id.as_str()).collect(),
            entry: "load",
            name: ("Load", "Last"),
            fields: &["forceN", "action", "bearingLengthM", "distanceA1M", "positionM"],
            new_row: new_load_json(ctx.document),
            add: ("Add a concentrated load", "Einzellast hinzufügen"),
            remove: ("Remove the load", "Last entfernen"),
        }),
        None => SignatureGroup { key, title, rows: Vec::new() }.into(),
    };
    let groups = vec![
        SignatureGroup { key: format!("{body}.stations"), title: chrome("e at top, middle and bottom (6.1.2.2)", "e an Kopf, Mitte und Fuß (6.1.2.2)", ctx.locale), rows: stations(ctx, body, "ecc", ["e_top", "e_mk", "e_bottom"], &ecc)? }.into(),
        SignatureGroup { key: format!("{body}.declared"), title: chrome("Declared eccentricities", "Angesetzte Ausmitten", ctx.locale), rows: signature_field_rows(body, &signature, &blocks::paths(&wall.id, "walls", &["eccentricityTopM", "eccentricityBottomM", "slabBearingDepthM", "thicknessM"]))? }.into(),
        loads,
        status_group(ctx, body, &wall.id)?.into(),
    ];
    let alternative = match ecc.as_slice() {
        [top, middle, bottom] => format!("{}: e {} {} mm, {} {} mm, {} {} mm.", wall_name(wall, ctx.locale), chrome("top", "Kopf", ctx.locale), number_text(top * 1000.0, ctx.locale), chrome("middle", "Mitte", ctx.locale), number_text(middle * 1000.0, ctx.locale), chrome("bottom", "Fuß", ctx.locale), number_text(bottom * 1000.0, ctx.locale)),
        _ => chrome("The eccentricity is not available for this wall.", "Die Ausmitte ist für diese Wand nicht verfügbar.", ctx.locale),
    };
    let alternative = format!("{alternative} {}: {case_text}.", chrome("Concentrated loads", "Einzellasten", ctx.locale));
    render_signature_window(body, &chrome("Eccentricity at top, middle and bottom", "Ausmitte an Kopf, Mitte und Fuß", ctx.locale), &alternative, groups, &drawn, ctx.controller, ctx.windows, ctx.locale)
}
//#endregion 🔖️Eccentricity

//#region 🔖️Lateral
/// 🪟️ The lateral-load window: the coefficient α₁ and the lateral capacity over the aspect ratio of the wall panel (EN 1996-1-1, 6.3) with the typed rows of the wind and earth action of the selected, else the first load case, named with its number, and the geometry of the panel.
pub fn render_lateral(body: &str, ctx: &Ctx<'_>) -> UiAssemblyResult<BuiltNode> {
    let Some(wall) = pick_wall(ctx.document, ctx.selected) else { return empty(ctx) };
    let tree = ctx.document.to_value();
    let signature = signature_context(ctx, &tree);
    let drawn = pick_diagrams(&diagrams(ctx.document, ctx.report, Some(&wall.id)), &["lateral-alpha:", "lateral-capacity:"]);
    let picked = pick_load_case(wall, ctx.selected);
    let case_text = load_case_text(wall, picked, ctx.locale);
    let action_paths: Vec<String> = picked.map(|(_, case)| ["qPWindPa", "cPe", "hKEarthN"].map(|field| format!("walls[id={}].loadCases[id={}].{field}", wall.id, case.id)).to_vec()).unwrap_or_default();
    let groups = vec![
        SignatureGroup { key: format!("{body}.actions"), title: format!("{} – {case_text}", chrome("Wind and earth action (6.3)", "Wind- und Erddruckeinwirkung (6.3)", ctx.locale)), rows: signature_field_rows(body, &signature, &action_paths)? },
        SignatureGroup { key: format!("{body}.panel"), title: chrome("Panel geometry and supports", "Tafelgeometrie und Auflager", ctx.locale), rows: signature_field_rows(body, &signature, &blocks::paths(&wall.id, "walls", &["lengthM", "heightM", "thicknessM", "supportSides", "soilHeightM"]))? },
        status_group(ctx, body, &wall.id)?,
    ];
    let alternative = format!("{}: {} m × {} m, {} {}. {}: {case_text}.", wall_name(wall, ctx.locale), metres(wall.length_m, ctx.locale), metres(wall.height_m, ctx.locale), wall.support_sides, chrome("held sides", "gehaltene Seiten", ctx.locale), chrome("Wind and earth action", "Wind- und Erddruckeinwirkung", ctx.locale));
    render_signature_window(body, &chrome("Lateral loads on the wall panel", "Horizontallasten auf die Wandtafel", ctx.locale), &alternative, groups, &drawn, ctx.controller, ctx.windows, ctx.locale)
}
//#endregion 🔖️Lateral

/// 🪟️ The body of a signature role, `None` for a role that is no signature window.
pub fn render(role: &str, body: &str, ctx: &Ctx<'_>) -> Option<UiAssemblyResult<BuiltNode>> {
    match role {
        ROLE_ELEVATION => Some(render_elevation(body, ctx)),
        ROLE_REDUCTION => Some(render_reduction(body, ctx)),
        ROLE_ECCENTRICITY => Some(render_eccentricity(body, ctx)),
        ROLE_LATERAL => Some(render_lateral(body, ctx)),
        _ => None,
    }
}

/// 🔎️ The role a body key of this app belongs to.
pub fn role_of_body(viewer: bool, body: &str) -> Option<&'static str> {
    [ROLE_ELEVATION, ROLE_REDUCTION, ROLE_ECCENTRICITY, ROLE_LATERAL].into_iter().find(|role| blocks::body_key(VARIANT, viewer, role) == body)
}

//#region 🧪️SelectionCases
#[cfg(test)]
#[path = "🧪️tests/🖱️selection-cases/🦀️.rs"]
pub mod selection_cases;
//#endregion 🧪️SelectionCases
