//! 🖐️ EN 1999 handcrafted workspace, shared by the editor and the read-only viewer: the three modes of the aluminium workflow (members, HAZ and welds, stability), their window trees per device class and the three signature windows. With a controller the signature rows edit through `setField`, `insertItem` and `removeItem`; without one (the viewer) the same rows read.
//!
//! 🔗️ Drawings: [`semio_s_artifact_norm_en1999_scene::handcrafted`]; building blocks: [`semio_s_plugin_norm_app_surface`] (`Workspace`, `render_signature_window`).

use semio_framework_value::ToValue;
use semio_plugin::{BuiltNode, TreeWindows, UiAssemblyResult};
use semio_s_artifact_norm_en1999_model::{AluminiumMember, En1999Snapshot};
use semio_s_artifact_norm_en1999_scene::{diagrams, handcrafted};
use semio_s_plugin_norm_app_surface::handcrafted_panels::number_text;
use semio_s_plugin_norm_app_surface::{chrome, norm_ui_label, pane_column, pane_row, pane_tabs, pane_tabs_active, pane_window, pick_diagrams, render_signature_window, render_text, signature_choice_rows, signature_entity_of, signature_field_rows, signature_insert_row, signature_remove_row, signature_status_row, signature_table_row, blocks, ChoiceOption, ChoiceValue, FieldKind, NormFieldMetaFn, SignatureContext, SignatureGroup, UnitSystem, Workspace, WorkspaceMode};
use semio_s_plugin_norm_compliance::CheckReport;
use semio_ui_locale::Locale;

//#region 🔖️Roles
pub const VARIANT: &str = "en1999";
pub const MODE_MEMBERS: &str = "members";
pub const MODE_HAZ: &str = "haz";
pub const MODE_STABILITY: &str = "stability";
pub const ROLE_ALLOY: &str = "alloy";
pub const ROLE_HAZ: &str = "haz";
pub const ROLE_BUCKLING: &str = "buckling";

/// 🪟️ The signature windows with their title and icon, in workspace order.
pub const SIGNATURE: [blocks::SignatureWindow<'static>; 3] = [
    (ROLE_ALLOY, ("Alloy and temper", "Legierung und Zustand"), "layers"),
    (ROLE_HAZ, ("Section and heat-affected zones", "Querschnitt und Wärmeeinflusszonen"), "flame"),
    (ROLE_BUCKLING, ("Buckling classes", "Knickklassen"), "chart-line"),
];
//#endregion 🔖️Roles

//#region 🔖️Workspace
/// 🖐️ The workspace of the editor (`viewer` false) or the viewer: members (alloy and temper), HAZ and welds (section with heat-affected zones) and stability (buckling classes), each with its own window tree per device class. The viewer drops the outliner and the properties window.
pub fn workspace(viewer: bool) -> Workspace {
    let w = pane_window;
    let members = if viewer {
        WorkspaceMode::new(MODE_MEMBERS, "Members", "Bauteile", "ruler", &[ROLE_ALLOY], pane_row(vec![(0.5, w(ROLE_ALLOY)), (0.5, pane_column(vec![(0.5, w("viewport")), (0.5, pane_tabs(&["checks", "diagrams"]))]))]), pane_row(vec![(0.5, pane_tabs(&[ROLE_ALLOY, "viewport"])), (0.5, pane_tabs(&["checks", "diagrams"]))]), pane_tabs_active(&["alloy", "viewport", "checks", "diagrams"], ROLE_ALLOY))
    } else {
        WorkspaceMode::new(
            MODE_MEMBERS,
            "Members",
            "Bauteile",
            "ruler",
            &[ROLE_ALLOY],
            pane_row(vec![(0.2, pane_column(vec![(0.45, w("outliner")), (0.55, w("properties"))])), (0.4, w(ROLE_ALLOY)), (0.4, pane_column(vec![(0.5, w("viewport")), (0.5, pane_tabs(&["checks", "diagrams"]))]))]),
            pane_row(vec![(0.5, pane_tabs(&[ROLE_ALLOY, "viewport"])), (0.5, pane_tabs(&["properties", "checks", "diagrams", "outliner"]))]),
            pane_tabs_active(&["alloy", "properties", "viewport", "checks", "diagrams", "outliner"], ROLE_ALLOY),
        )
    };
    let haz = if viewer {
        WorkspaceMode::new(MODE_HAZ, "HAZ and welds", "WEZ und Schweißnähte", "flame", &[ROLE_HAZ], pane_row(vec![(0.55, w(ROLE_HAZ)), (0.45, pane_column(vec![(0.5, w("viewport")), (0.5, pane_tabs(&["checks", "diagrams"]))]))]), pane_column(vec![(0.55, w(ROLE_HAZ)), (0.45, pane_tabs(&["viewport", "checks", "diagrams"]))]), pane_tabs_active(&["haz", "viewport", "checks", "diagrams"], ROLE_HAZ))
    } else {
        WorkspaceMode::new(
            MODE_HAZ,
            "HAZ and welds",
            "WEZ und Schweißnähte",
            "flame",
            &[ROLE_HAZ],
            pane_row(vec![(0.5, w(ROLE_HAZ)), (0.25, pane_column(vec![(0.5, w("viewport")), (0.5, w("diagrams"))])), (0.25, pane_column(vec![(0.5, pane_tabs(&["properties", "outliner"])), (0.5, w("checks"))]))]),
            pane_column(vec![(0.55, w(ROLE_HAZ)), (0.45, pane_row(vec![(0.5, pane_tabs(&["viewport", "diagrams"])), (0.5, pane_tabs(&["properties", "checks", "outliner"]))]))]),
            pane_tabs_active(&["haz", "properties", "viewport", "checks", "diagrams", "outliner"], ROLE_HAZ),
        )
    };
    let stability = if viewer {
        WorkspaceMode::new(MODE_STABILITY, "Stability", "Stabilität", "chart-line", &[ROLE_BUCKLING], pane_column(vec![(0.6, pane_row(vec![(0.5, w(ROLE_BUCKLING)), (0.5, w("diagrams"))])), (0.4, pane_row(vec![(0.5, w("viewport")), (0.5, w("checks"))]))]), pane_column(vec![(0.55, w(ROLE_BUCKLING)), (0.45, pane_tabs(&["diagrams", "viewport", "checks"]))]), pane_tabs_active(&["buckling", "diagrams", "viewport", "checks"], ROLE_BUCKLING))
    } else {
        WorkspaceMode::new(
            MODE_STABILITY,
            "Stability",
            "Stabilität",
            "chart-line",
            &[ROLE_BUCKLING],
            pane_column(vec![(0.6, pane_row(vec![(0.3, pane_tabs(&["properties", "outliner"])), (0.7, w(ROLE_BUCKLING))])), (0.4, pane_row(vec![(0.5, w("viewport")), (0.5, pane_tabs(&["checks", "diagrams"]))]))]),
            pane_row(vec![(0.5, pane_tabs(&[ROLE_BUCKLING, "viewport", "diagrams"])), (0.5, pane_tabs(&["properties", "checks", "outliner"]))]),
            pane_tabs_active(&["buckling", "properties", "viewport", "checks", "diagrams", "outliner"], ROLE_BUCKLING),
        )
    };
    Workspace { variant: VARIANT, modes: vec![members, haz, stability] }
}
//#endregion 🔖️Workspace

//#region 🔖️Context
/// 🧭️ Everything one signature window reads: the document and its report, the ids the user selected, the controller (`None` in the viewer), the field meta of the standard, the locale and the tree windows of its body.
pub struct Ctx<'a> {
    pub document: &'a En1999Snapshot,
    pub report: &'a CheckReport,
    pub selected: &'a [String],
    pub controller: Option<&'static str>,
    pub meta_fn: Option<NormFieldMetaFn>,
    pub locale: Locale,
    pub windows: &'a TreeWindows<'a>,
}

/// 🧱️ The member the window shows: the selected member, else the member of a selected weld run, else the first member.
pub fn pick_member<'a>(document: &'a En1999Snapshot, selected: &[String]) -> Option<&'a AluminiumMember> {
    let ids: Vec<&str> = selected.iter().map(|id| signature_entity_of(id)).collect();
    ids.iter()
        .find_map(|id| document.members.iter().find(|member| member.id == *id))
        .or_else(|| ids.iter().find_map(|id| document.weld_runs.iter().find(|run| run.id == *id).and_then(|run| document.members.iter().find(|member| member.id == run.member_id))))
        .or_else(|| document.members.first())
}

fn signature_context<'a>(ctx: &Ctx<'a>, tree: &'a semio_framework_value::DslValue) -> SignatureContext<'a> {
    SignatureContext { tree, controller: ctx.controller, meta_fn: ctx.meta_fn, locale: ctx.locale, system: UnitSystem::Engineering }
}

fn empty(ctx: &Ctx<'_>) -> UiAssemblyResult<BuiltNode> {
    render_text(chrome("No member in the document.", "Kein Bauteil im Dokument.", ctx.locale))
}

fn status_group(ctx: &Ctx<'_>, base: &str, entity: &str) -> UiAssemblyResult<SignatureGroup> {
    let rows = match semio_s_plugin_norm_app_surface::signature_worst_check(ctx.report, entity, "en1999.") {
        Some(check) => vec![signature_status_row(format!("{base}.status"), &chrome(&check.title.en, &check.title.de, ctx.locale), check.status, Some(check.utilization), ctx.locale)?],
        None => vec![semio_plugin::tree_item_desc(format!("{base}.status"), norm_ui_label(chrome("No check", "Kein Nachweis", ctx.locale))?, None)?],
    };
    Ok(SignatureGroup { key: format!("{base}.status-group"), title: chrome("Governing check", "Maßgebender Nachweis", ctx.locale), rows })
}
//#endregion 🔖️Context

//#region 🔖️Alloy
/// 🧪️ The alloy and temper options the field meta of the standard offers for a material path, each with the localized label of the designation.
pub fn alloy_options(ctx: &Ctx<'_>, path: &str) -> Vec<ChoiceOption> {
    match ctx.meta_fn.and_then(|meta| meta(path)).map(|spec| spec.kind) {
        Some(FieldKind::Choice(choices)) => choices.iter().map(|choice| ChoiceOption { value: ChoiceValue::Text(choice.value.to_owned()), en: choice.label_en.to_owned(), de: choice.label_de.to_owned(), detail: None }).collect(),
        _ => Vec::new(),
    }
}

/// 🪟️ The alloy and temper window: the registered designations of EN 1999-1-1, Table 3.2 as a picker with the selected one marked, the product form of the material, the ρ_haz curves of the chosen alloy over the plate thickness and the length and support of the member.
pub fn render_alloy(body: &str, ctx: &Ctx<'_>) -> UiAssemblyResult<BuiltNode> {
    let Some(member) = pick_member(ctx.document, ctx.selected) else { return empty(ctx) };
    let Some(material) = ctx.document.materials.iter().find(|material| material.id == member.material_id) else { return empty(ctx) };
    let tree = ctx.document.to_value();
    let signature = signature_context(ctx, &tree);
    let path = format!("materials[id={}].designation", material.id);
    let options = alloy_options(ctx, &path);
    let drawn = pick_diagrams(&diagrams(ctx.document, ctx.report, Some(&member.id)), &["haz:", "hazwidth:"]);
    let groups = vec![
        SignatureGroup { key: format!("{body}.alloy"), title: chrome("Alloy and temper (3.2, Table 3.2)", "Legierung und Zustand (3.2, Tabelle 3.2)", ctx.locale), rows: signature_choice_rows(body, &signature, &path, &options, &ChoiceValue::Text(material.designation.clone()))? },
        SignatureGroup { key: format!("{body}.material"), title: chrome("Material and member", "Werkstoff und Bauteil", ctx.locale), rows: signature_field_rows(body, &signature, &[blocks::paths(&material.id, "materials", &["productForm"]), blocks::paths(&member.id, "members", &["length", "support"])].concat())? },
        status_group(ctx, body, &member.id)?,
    ];
    let alternative = format!("{} {}: {} {}.", chrome("Member", "Bauteil", ctx.locale), member.id, chrome("alloy and temper", "Legierung und Zustand", ctx.locale), material.designation);
    render_signature_window(body, &chrome("Alloy and temper picker", "Auswahl von Legierung und Zustand", ctx.locale), &alternative, groups, &drawn, ctx.controller, ctx.windows, ctx.locale)
}
//#endregion 🔖️Alloy

//#region 🔖️Haz
fn new_weld_json(member: &AluminiumMember, element: &str, count: usize) -> String {
    format!("{{\"id\":\"w{}\",\"memberId\":\"{}\",\"elementId\":\"{element}\",\"start\":0.0,\"length\":1.0,\"offset\":0.0,\"throat\":0.004,\"process\":\"mig\",\"tJunction\":false,\"direction\":\"longitudinal\",\"hazExtent\":0.0}}", count + 1, member.id)
}

/// 🪟️ The section and HAZ window: the plates of the section with the heat-affected zone of every weld shaded, the typed rows of the plates (width, thickness, weld position), the weld runs of the member with insert and remove, the ρ_haz curves and the weld runs along the member.
pub fn render_haz(body: &str, ctx: &Ctx<'_>) -> UiAssemblyResult<BuiltNode> {
    let Some(member) = pick_member(ctx.document, ctx.selected) else { return empty(ctx) };
    let tree = ctx.document.to_value();
    let signature = signature_context(ctx, &tree);
    let section = ctx.document.sections.iter().find(|section| section.id == member.section_id);
    let plate_paths: Vec<String> = section.map(|section| section.elements.iter().flat_map(|element| ["width", "thickness", "welded", "weldPosition"].map(|field| format!("sections[id={}].elements[id={}].{field}", section.id, element.id))).collect()).unwrap_or_default();
    let mut weld_rows = Vec::new();
    for (index, run) in ctx.document.weld_runs.iter().enumerate().filter(|(_, run)| run.member_id == member.id) {
        weld_rows.extend(signature_field_rows(body, &signature, &blocks::paths(&run.id, "weldRuns", &["elementId", "start", "length", "offset", "throat", "hazExtent"]))?);
        weld_rows.extend(signature_remove_row(body, &signature, "weldRuns", index, &format!("Remove weld run {}", run.id), &format!("Schweißnaht {} entfernen", run.id))?);
    }
    let element = section.and_then(|section| section.elements.iter().find(|element| element.welded).or(section.elements.first())).map_or("", |element| element.id.as_str());
    weld_rows.extend(signature_insert_row(body, &signature, "weldRuns", ctx.document.weld_runs.len(), &new_weld_json(member, element, ctx.document.weld_runs.len()), "Add a weld run", "Schweißnaht hinzufügen")?);
    let mut drawn: Vec<_> = handcrafted::haz_section(ctx.document, member).into_iter().collect();
    drawn.extend(pick_diagrams(&diagrams(ctx.document, ctx.report, Some(&member.id)), &["haz:", "hazwidth:", "weld-runs:"]));
    let welded = section.map_or(0, |section| section.elements.iter().filter(|element| element.welded).count());
    let groups = vec![
        SignatureGroup { key: format!("{body}.plates"), title: chrome("Plates of the section (6.1.6.3)", "Bleche des Querschnitts (6.1.6.3)", ctx.locale), rows: signature_field_rows(body, &signature, &plate_paths)? },
        SignatureGroup { key: format!("{body}.welds"), title: chrome("Weld runs of the member", "Schweißnähte des Bauteils", ctx.locale), rows: weld_rows },
        status_group(ctx, body, &member.id)?,
    ];
    let alternative = format!("{} {}: {} {}, {} {}.", chrome("Member", "Bauteil", ctx.locale), member.id, welded, chrome("welded plates", "geschweißte Bleche", ctx.locale), ctx.document.weld_runs.iter().filter(|run| run.member_id == member.id).count(), chrome("weld runs", "Schweißnähte", ctx.locale));
    render_signature_window(body, &chrome("Section with heat-affected zones", "Querschnitt mit Wärmeeinflusszonen", ctx.locale), &alternative, groups, &drawn, ctx.controller, ctx.windows, ctx.locale)
}
//#endregion 🔖️Haz

//#region 🔖️Buckling
fn column_values<'a>(diagram: &'a semio_s_plugin_norm_structural_scene::Diagram2d, en: &str) -> &'a [f64] {
    diagram.table_twin.columns.iter().find(|column| column.header.en == en).map(|column| column.values.as_slice()).unwrap_or_default()
}

/// 🪟️ The buckling class window: the cross-section class of every plate (β/ε against the limits of Table 6.2, class 1 to 4, ρ_c) as table rows, the buckling curves of the member by class and the lateral-torsional curve, with the typed rows of the buckling lengths, the lateral-torsional length and the support.
pub fn render_buckling(body: &str, ctx: &Ctx<'_>) -> UiAssemblyResult<BuiltNode> {
    let Some(member) = pick_member(ctx.document, ctx.selected) else { return empty(ctx) };
    let tree = ctx.document.to_value();
    let signature = signature_context(ctx, &tree);
    let drawn = pick_diagrams(&diagrams(ctx.document, ctx.report, Some(&member.id)), &["buckling:", "class:", "ltb:"]);
    let class = drawn.iter().find(|diagram| diagram.id.starts_with("class:"));
    let (slenderness, number, rho) = class.map(|diagram| (column_values(diagram, "Slenderness β/ε"), column_values(diagram, "Class"), column_values(diagram, "Reduction ρ_c"))).unwrap_or_default();
    let rows = slenderness.iter().enumerate().map(|(index, beta)| signature_table_row(format!("{body}.class.{index}"), &format!("{} {}", chrome("Plate", "Blech", ctx.locale), index + 1), &[format!("β/ε {}", number_text(*beta, ctx.locale)), format!("{} {}", chrome("Class", "Klasse", ctx.locale), number.get(index).map_or("–".to_owned(), |class| number_text(*class, ctx.locale))), format!("ρ_c {}", rho.get(index).map_or("–".to_owned(), |rho| number_text(*rho, ctx.locale)))])).collect::<UiAssemblyResult<Vec<_>>>()?;
    let groups = vec![
        SignatureGroup { key: format!("{body}.classes"), title: chrome("Cross-section class per plate (6.1.4, Table 6.2)", "Querschnittsklasse je Blech (6.1.4, Tabelle 6.2)", ctx.locale), rows },
        SignatureGroup { key: format!("{body}.lengths"), title: chrome("Buckling lengths and support (6.3)", "Knicklängen und Lagerung (6.3)", ctx.locale), rows: signature_field_rows(body, &signature, &blocks::paths(&member.id, "members", &["bucklingLengthY", "bucklingLengthZ", "bucklingLengthT", "ltbLength", "c1", "restrainedLtb", "support"]))? },
        status_group(ctx, body, &member.id)?,
    ];
    let governing = number.iter().copied().fold(0.0, f64::max);
    let alternative = format!("{} {}: {} {}, {} {}.", chrome("Member", "Bauteil", ctx.locale), member.id, slenderness.len(), chrome("plates", "Bleche", ctx.locale), chrome("highest class", "höchste Klasse", ctx.locale), number_text(governing, ctx.locale));
    render_signature_window(body, &chrome("Buckling classes and buckling curves", "Knickklassen und Knickkurven", ctx.locale), &alternative, groups, &drawn, ctx.controller, ctx.windows, ctx.locale)
}
//#endregion 🔖️Buckling

/// 🪟️ The body of a signature role, `None` for a role that is no signature window.
pub fn render(role: &str, body: &str, ctx: &Ctx<'_>) -> Option<UiAssemblyResult<BuiltNode>> {
    match role {
        ROLE_ALLOY => Some(render_alloy(body, ctx)),
        ROLE_HAZ => Some(render_haz(body, ctx)),
        ROLE_BUCKLING => Some(render_buckling(body, ctx)),
        _ => None,
    }
}

/// 🔎️ The role a body key of this app belongs to.
pub fn role_of_body(viewer: bool, body: &str) -> Option<&'static str> {
    [ROLE_ALLOY, ROLE_HAZ, ROLE_BUCKLING].into_iter().find(|role| blocks::body_key(VARIANT, viewer, role) == body)
}
