//! 📶️ order an engineer builds a model (geometry, then restraints, then actions, then the properties
//! 📄️ Fem3d play app panel — the artifact tree (outliner): every document entity as one row, in the
//! they reference).
//!
//! 🕹️ The tree is bound to the framework-owned `"fem3d"` interaction domain and every row's key is
//! the RAW entity id, so a row click, a viewport pick and the inspector address the one selection.
//! Picking is declared, not bound: the tree carries ONE `interactionSelect` and each row names the
//! granularity it picks at, so a wide section costs no argument arena at all.
//! 🪟️ Every section and every nesting row is a WINDOW over its own list: the host says which slice it
//! is looking at (`ViewModel::tree_windows`), the guest materialises exactly that slice and stamps the
//! full `total` beside it. A document past one viewport streams; it never truncates and it never
//! closes a section with a `+N` row (see `semio_plugin::TreeWindows`).

use semio_s_artifact_fem_3d_editor_interaction::editor::fem3d::interaction::fem3d_entity_target;
use semio_s_artifact_fem_3d_editor_interaction::editor::fem3d::interaction::fem3d_load_target;
use semio_s_artifact_fem_3d_editor_interaction::editor::fem3d::interaction::Fem3dInteractionSnapshot;
use semio_s_artifact_fem_3d_editor_interaction::editor::fem3d::interaction::FEM3D_GRANULARITY_COMBINATION;
use semio_s_artifact_fem_3d_editor_interaction::editor::fem3d::interaction::FEM3D_GRANULARITY_ELEMENT;
use semio_s_artifact_fem_3d_editor_interaction::editor::fem3d::interaction::FEM3D_GRANULARITY_LOAD;
use semio_s_artifact_fem_3d_editor_interaction::editor::fem3d::interaction::FEM3D_GRANULARITY_LOAD_CASE;
use semio_s_artifact_fem_3d_editor_interaction::editor::fem3d::interaction::FEM3D_GRANULARITY_MATERIAL;
use semio_s_artifact_fem_3d_editor_interaction::editor::fem3d::interaction::FEM3D_GRANULARITY_NODE;
use semio_s_artifact_fem_3d_editor_interaction::editor::fem3d::interaction::FEM3D_GRANULARITY_SECTION;
use semio_s_artifact_fem_3d_editor_interaction::editor::fem3d::interaction::FEM3D_GRANULARITY_SOLID;
use semio_s_artifact_fem_3d_editor_interaction::editor::fem3d::interaction::FEM3D_GRANULARITY_SUPPORT;
use semio_s_artifact_fem_3d_editor_interaction::editor::fem3d::interaction::FEM3D_INTERACTION_DOMAIN;
use semio_s_artifact_fem_3d_editor_terminology::editor::fem3d::terminology::Fem3dLabels;
use semio_s_artifact_fem_3d_editor_terminology::editor::fem3d::terminology::ui_label;
use semio_s_artifact_fem_3d_editor_terminology::editor::fem3d::terminology::FEM3D_PLAY_CONTROLLER_ID;
use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::structure::element_id;
use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::structure::load_id;
use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::snapshot::Fem3dSnapshot;
use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::structure::FemCombination;
use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::structure::FemDof;
use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::structure::FemElement;
use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::structure::FemLoad;
use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::structure::FemLoadCase;
use semio_s_fem_material::volumetric::FemMaterial;
use semio_s_fem_node::volumetric::FemNode;
use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::structure::FemSection;
use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::structure::FemSolid;
use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::structure::FemSupport;
use semio_plugin::plugin_app_close_prelude::Buildable;
use semio_plugin::plugin_app_close_prelude::BuiltNode;
use semio_plugin::plugin_app_close_prelude::HasBase;
use semio_ui_contract::Label as UiLabel;
use semio_plugin::tree_item_desc;
use semio_plugin::tree_window_item;
use semio_ui_locale::LabelText;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::PanelGroup;
use semio_plugin::PanelTabDefinition;
use semio_plugin::PanelTabKind;
use semio_plugin::PanelTreeBuilder;
use semio_plugin::PluginAssemblyError;
use semio_plugin::TreeWindows;
use semio_plugin::UiAssemblyResult;
use semio_plugin::UiText;
use semio_plugin::FRAMEWORK_PANEL_TAB_ARTIFACT_ID;
use semio_plugin::FRAMEWORK_PANEL_TAB_ARTIFACT_LABEL;
use semio_ui_contract as ui;

//#region 🔖️Constants
pub const BODY_KEY: &str = "fem3d.play.artifact";
/// 🌳️ Id namespace every section key is minted under; row keys stay RAW entity ids.
pub const TREE_NAMESPACE: &str = "fem3d-play-artifact";
/// 🧾️ Sections this tree assembles, in order — nodes, elements, solids, supports, load cases,
/// combinations, materials, sections.
pub const SECTIONS: usize = 8;
/// 🎯️ Ids the builder records as selected/hovered — one `UiFixedList`, so a wider selection marks
/// its first page rather than refusing the whole render.
pub const MARKED_IDS_LIMIT: usize = semio_ui_contract::UI_FIXED_LIST_ITEMS;
//#endregion 🔖️Constants

//#region 🔖️Definition
pub fn definition() -> PanelTabDefinition {
    PanelTabDefinition { kind: PanelTabKind::App(FRAMEWORK_PANEL_TAB_ARTIFACT_ID.into()), label: LocalizedLabel::native(FRAMEWORK_PANEL_TAB_ARTIFACT_LABEL, "Dokument"), group: PanelGroup::Workbench, body_key: Some(BODY_KEY.into()), children: Vec::new() }
}
//#endregion 🔖️Definition

//#region 🔖️UiValues
fn capacity_error(what: &'static str) -> PluginAssemblyError {
    PluginAssemblyError::new("ui.fixed-capacity", what)
}

fn icon_text(icon: &str) -> UiAssemblyResult<UiText> {
    UiText::try_from_str(icon).ok_or_else(|| capacity_error("fem3d artifact icon admission failed"))
}

fn granularity_text(granularity: &str) -> UiAssemblyResult<UiText> {
    UiText::try_from_str(granularity).ok_or_else(|| capacity_error("fem3d artifact granularity admission failed"))
}
//#endregion 🔖️UiValues

//#region 🔖️Formatting
/// 🔢️ Display spelling of one scalar: scientific below a milli and above a mega (a section's `iy`
/// reads `3.69e-5`, never `0.0000369`), plain otherwise, and always with the typographic minus.
pub fn fem3d_scalar(value: f64) -> String {
    let magnitude = value.abs();
    let text = if value == 0.0 || (1e-3..1e6).contains(&magnitude) { format!("{value}") } else { format!("{value:.2e}") };
    typographic_minus(&text)
}

/// 📐️ A coordinate: always two decimals, so a column of nodes reads as a column.
pub fn fem3d_coordinate(value: f64) -> String {
    typographic_minus(&format!("{value:.2}"))
}

fn typographic_minus(text: &str) -> String {
    match text.strip_prefix('-') {
        Some(rest) => format!("−{rest}"),
        None => text.to_string(),
    }
}

/// 🔒️ The ISO symbol of one degree of freedom — identical in every locale.
pub fn dof_symbol(dof: FemDof) -> &'static str {
    match dof {
        FemDof::Tx => "Tx",
        FemDof::Ty => "Ty",
        FemDof::Tz => "Tz",
        FemDof::Rx => "Rx",
        FemDof::Ry => "Ry",
        FemDof::Rz => "Rz",
    }
}

pub fn fem3d_node_label(node: &FemNode) -> String {
    format!("{} · ({}, {}, {})", node.id.as_str(), fem3d_coordinate(node.x), fem3d_coordinate(node.y), fem3d_coordinate(node.z))
}

pub fn fem3d_element_label(element: &FemElement, labels: &Fem3dLabels) -> String {
    match element {
        FemElement::Bar { id, start, end, .. } => format!("{id} · {} {start} → {end}", labels.bar.as_str()),
        FemElement::Frame { id, start, end, .. } => format!("{id} · {} {start} → {end}", labels.frame.as_str()),
    }
}

pub fn fem3d_solid_label(solid: &FemSolid, labels: &Fem3dLabels) -> String {
    format!("{} · {} · {} {} · {} {}", solid.id, solid.name, solid.outline.len(), labels.points.as_str(), labels.axis.as_str(), solid.axis.key().to_ascii_uppercase())
}

pub fn fem3d_support_label(support: &FemSupport, labels: &Fem3dLabels) -> String {
    let dofs = support.fixed.iter().map(|dof| dof_symbol(*dof)).collect::<Vec<_>>().join(" ");
    let dofs = if dofs.is_empty() { labels.none.as_str().to_string() } else { dofs };
    let target = if support.face.is_none() { support.node_id.clone() } else { format!("{} {} {}", support.face.solid_id, labels.face.as_str(), support.face.index) };
    let spring = if support.spring.is_zero() { String::new() } else { format!(" · {}", labels.spring.as_str()) };
    format!("{} · {target} · {dofs}{spring}", support.id)
}

pub fn fem3d_load_label(load: &FemLoad, labels: &Fem3dLabels) -> String {
    match load {
        FemLoad::Nodal { node_id, dof, value, .. } => format!("{} {} N @ {node_id}", dof_symbol(*dof), fem3d_scalar(*value)),
        FemLoad::MemberUdl { element_id, wx, wy, wz, .. } => {
            let components = [(labels.wx.as_str(), *wx), (labels.wy.as_str(), *wy), (labels.wz.as_str(), *wz)].into_iter().filter(|(_, value)| *value != 0.0).map(|(name, value)| format!("{name} {}", fem3d_scalar(value))).collect::<Vec<_>>();
            let spelled = if components.is_empty() { format!("{} 0", labels.wz.as_str()) } else { components.join(" · ") };
            format!("{spelled} N/m @ {element_id}")
        }
        FemLoad::Area { solid_id, pressure, .. } => format!("{} Pa @ {solid_id}", fem3d_scalar(*pressure)),
        FemLoad::Face { solid_id, face, fx, fy, fz, .. } => format!("{} / {} / {} Pa @ {solid_id} {} {face}", fem3d_scalar(*fx), fem3d_scalar(*fy), fem3d_scalar(*fz), labels.face.as_str()),
        FemLoad::Point { solid_id, x, y, z, fx, fy, fz, .. } => format!("{} / {} / {} N @ {solid_id} ({}, {}, {})", fem3d_scalar(*fx), fem3d_scalar(*fy), fem3d_scalar(*fz), fem3d_scalar(*x), fem3d_scalar(*y), fem3d_scalar(*z)),
        FemLoad::Thermal { solid_id, delta_t, .. } => format!("{} K @ {solid_id}", fem3d_scalar(*delta_t)),
        FemLoad::MemberThermal { element_id, delta_t, .. } => format!("{} K @ {element_id}", fem3d_scalar(*delta_t)),
        FemLoad::Prescribed { node_id, dof, value, .. } => format!("{} {} @ {node_id}", dof_symbol(*dof), fem3d_scalar(*value)),
    }
}

pub fn fem3d_load_case_label(case: &FemLoadCase, labels: &Fem3dLabels) -> String {
    let count = case.loads.len();
    let noun = if count == 1 { labels.load.as_str() } else { labels.loads.as_str() };
    let mut text = format!("{} · {count} {noun}", case.name);
    if case.self_weight {
        text.push_str(" · ");
        text.push_str(labels.self_weight.as_str());
    }
    text
}

pub fn fem3d_combination_label(combination: &FemCombination) -> String {
    let terms = combination.terms.iter().map(|(case_id, factor)| format!("{} {case_id}", fem3d_scalar(*factor))).collect::<Vec<_>>().join(" + ");
    if terms.is_empty() {
        combination.name.clone()
    } else {
        format!("{} · {terms}", combination.name)
    }
}

/// 🧱️ `E` in gigapascals — the unit an engineer reads a stiffness in, never the raw 2.1e11 Pa.
pub fn fem3d_material_label(material: &FemMaterial) -> String {
    format!("{} · E {} GPa", material.name.as_str(), fem3d_scalar(material.e / 1e9))
}

pub fn fem3d_section_label(section: &FemSection) -> String {
    format!("{} · A {} m² · Iy {} m⁴", section.name, fem3d_scalar(section.area), fem3d_scalar(section.iy))
}
//#endregion 🔖️Formatting

//#region 🔖️Rows
/// 🌳️ One selectable entity row, keyed by the raw entity id and declared a pick target of the tree's
/// own `"fem3d"` domain at `granularity` — the very selection the World3d windows dispatch for a
/// viewport pick, so a row click and a viewport click land in one selection. It binds NOTHING and
/// carries no argument map: a page of rows authoring a pick map each is exactly what exhausts the
/// one-page `UiValue` argument arena and starves every panel rendered beside the tree, and focus and
/// delete live in the inspector for the same reason.
fn entity_item(id: &str, granularity: &str, label: &str, description: &LabelText, icon: &str, dimmed: bool) -> UiAssemblyResult<ui::TreeItemBuilder> {
    entity_item_text(id, granularity, label, description.as_str(), icon, dimmed)
}

/// 🌳️ [`entity_item`] with a description that is data rather than a label.
fn entity_item_text(id: &str, granularity: &str, label: &str, description: &str, icon: &str, dimmed: bool) -> UiAssemblyResult<ui::TreeItemBuilder> {
    let identity = if granularity == FEM3D_GRANULARITY_LOAD {
        let segments = protocol::wire::decode_scoped_identity(id).map_err(|_| capacity_error("fem3d load identity refused"))?;
        if !matches!(segments.as_slice(), [FEM3D_GRANULARITY_LOAD, _, _]) { return Err(capacity_error("fem3d load identity shape refused")); }
        id.to_string()
    } else { fem3d_entity_target(granularity, id).map_err(|_| capacity_error("fem3d entity identity refused"))? };
    let item = ui::tree_item(UiLabel(UiText::clipped(label))).try_id(&identity).map_err(|_| capacity_error("fem3d artifact row id admission failed"))?;
    Ok(item.icon(icon_text(icon)?).description(UiText::clipped(description)).dimmed(dimmed).granularity(granularity_text(granularity)?))
}

fn entity_row(id: &str, granularity: &str, label: &str, description: &LabelText, icon: &str, dimmed: bool) -> UiAssemblyResult<BuiltNode> {
    entity_item(id, granularity, label, description, icon, dimmed)?.default_open(false).try_build().map_err(|_| capacity_error("fem3d artifact row admission failed"))
}

/// 🔗️ One combination term: read-only, composite-keyed — a term is not a domain target, only the
/// combination that owns it is.
fn term_row(combination: &FemCombination, case_id: &str, factor: f64, labels: &Fem3dLabels) -> UiAssemblyResult<BuiltNode> {
    let id = format!("{TREE_NAMESPACE}.term.{}.{case_id}", combination.id);
    tree_item_desc(id, UiLabel(UiText::clipped(&format!("{} {case_id}", fem3d_scalar(factor)))), Some(labels.term.as_str().to_string()))
}
//#endregion 🔖️Rows

//#region 🔖️Predicates
fn section_label(noun: &LabelText, count: usize) -> UiAssemblyResult<UiLabel> {
    ui_label(format!("{} ({count})", noun.as_str()))
}

fn has_node(document: &Fem3dSnapshot, id: &str) -> bool {
    document.nodes.iter().any(|node| node.id.as_str() == id)
}

fn element_is_dangling(document: &Fem3dSnapshot, element: &FemElement) -> bool {
    let (start, end, material_id, section_id) = match element {
        FemElement::Bar { start, end, material_id, section_id, .. } | FemElement::Frame { start, end, material_id, section_id, .. } => (start, end, material_id, section_id),
    };
    !has_node(document, start) || !has_node(document, end) || !document.materials.iter().any(|material| material.id.as_str() == material_id.as_str()) || !document.sections.iter().any(|section| section.id == *section_id)
}

fn load_is_dangling(document: &Fem3dSnapshot, load: &FemLoad) -> bool {
    match load {
        FemLoad::Nodal { node_id, .. } | FemLoad::Prescribed { node_id, .. } => !has_node(document, node_id),
        FemLoad::MemberUdl { element_id: target, .. } | FemLoad::MemberThermal { element_id: target, .. } => !document.elements.iter().any(|element| element_id(element) == target),
        FemLoad::Area { solid_id, .. } | FemLoad::Face { solid_id, .. } | FemLoad::Point { solid_id, .. } | FemLoad::Thermal { solid_id, .. } => !document.solids.iter().any(|solid| &solid.id == solid_id),
    }
}
//#endregion 🔖️Predicates

//#region 🔖️Render
pub fn marked_ids(ids: &[String]) -> Vec<String> {
    ids.iter().take(MARKED_IDS_LIMIT).cloned().collect()
}

/// 🌳️ The outliner: nine windowed sections bound to the `"fem3d"` domain and marked from the live
/// interaction snapshot. Each section (and each load case / combination row that nests children)
/// materialises only the slice the host is looking at and stamps its own `total`.
pub fn build_artifact_tree(document: &Fem3dSnapshot, interaction: &Fem3dInteractionSnapshot, labels: &Fem3dLabels, windows: &TreeWindows<'_>) -> UiAssemblyResult<BuiltNode> {
    let placeholder = ui_label(labels.none.as_str())?;
    let nodes: Vec<&FemNode> = document.nodes.iter().collect();
    let materials: Vec<&FemMaterial> = document.materials.iter().collect();
    PanelTreeBuilder::new(TREE_NAMESPACE)?
        .window_section_or_placeholder(
            windows,
            &format!("{TREE_NAMESPACE}.nodes"),
            Some(section_label(&labels.nodes, document.nodes.len())?),
            true,
            &nodes,
            |node: &&FemNode| entity_row(node.id.as_str(), FEM3D_GRANULARITY_NODE, &fem3d_node_label(node), &labels.node, "circle-dot", false),
            placeholder.clone(),
        )?
        .window_section_or_placeholder(
            windows,
            &format!("{TREE_NAMESPACE}.elements"),
            Some(section_label(&labels.elements, document.elements.len())?),
            true,
            &document.elements,
            |element| entity_row(element_id(element), FEM3D_GRANULARITY_ELEMENT, &fem3d_element_label(element, labels), &labels.element, "minus", element_is_dangling(document, element)),
            placeholder.clone(),
        )?
        .window_section_or_placeholder(
            windows,
            &format!("{TREE_NAMESPACE}.solids"),
            Some(section_label(&labels.solids, document.solids.len())?),
            true,
            &document.solids,
            |solid| {
                let dimmed = !document.materials.iter().any(|material| material.id.as_str() == solid.material_id.as_str());
                entity_row(&solid.id, FEM3D_GRANULARITY_SOLID, &fem3d_solid_label(solid, labels), &labels.solid, "box", dimmed)
            },
            placeholder.clone(),
        )?
        .window_section_or_placeholder(
            windows,
            &format!("{TREE_NAMESPACE}.supports"),
            Some(section_label(&labels.supports, document.supports.len())?),
            true,
            &document.supports,
            |support| entity_row(&support.id, FEM3D_GRANULARITY_SUPPORT, &fem3d_support_label(support, labels), &labels.support, "triangle", !has_node(document, &support.node_id)),
            placeholder.clone(),
        )?
        .window_section_or_placeholder(
            windows,
            &format!("{TREE_NAMESPACE}.load-cases"),
            Some(section_label(&labels.load_cases, document.load_cases.len())?),
            true,
            &document.load_cases,
            |case| {
                let dimmed = case.loads.is_empty() && !case.self_weight;
                let item = entity_item(&case.id, FEM3D_GRANULARITY_LOAD_CASE, &fem3d_load_case_label(case, labels), &labels.load_case, "list", dimmed)?;
                tree_window_item(windows, item, &fem3d_entity_target(FEM3D_GRANULARITY_LOAD_CASE, &case.id).map_err(|_| capacity_error("fem3d load case identity refused"))?, true, &case.loads, |load| {
                    entity_row(&fem3d_load_target(&case.id, load_id(load)).map_err(|_| capacity_error("fem3d load identity refused"))?, FEM3D_GRANULARITY_LOAD, &fem3d_load_label(load, labels), &labels.load, "arrow-down", load_is_dangling(document, load))
                })
            },
            placeholder.clone(),
        )?
        .window_section_or_placeholder(
            windows,
            &format!("{TREE_NAMESPACE}.combinations"),
            Some(section_label(&labels.combinations, document.combinations.len())?),
            true,
            &document.combinations,
            |combination| {
                let dimmed = combination.terms.keys().any(|case_id| !document.load_cases.iter().any(|case| &case.id == case_id));
                let item = entity_item(&combination.id, FEM3D_GRANULARITY_COMBINATION, &fem3d_combination_label(combination), &labels.combination, "link", dimmed)?;
                let terms: Vec<(&String, &f64)> = combination.terms.iter().collect();
                tree_window_item(windows, item, &fem3d_entity_target(FEM3D_GRANULARITY_COMBINATION, &combination.id).map_err(|_| capacity_error("fem3d combination identity refused"))?, true, &terms, |(case_id, factor)| term_row(combination, case_id, **factor, labels))
            },
            placeholder.clone(),
        )?
        .window_section_or_placeholder(
            windows,
            &format!("{TREE_NAMESPACE}.materials"),
            Some(section_label(&labels.materials, document.materials.len())?),
            false,
            &materials,
            |material: &&FemMaterial| entity_row(material.id.as_str(), FEM3D_GRANULARITY_MATERIAL, &fem3d_material_label(material), &labels.material, "layers", false),
            placeholder.clone(),
        )?
        .window_section_or_placeholder(
            windows,
            &format!("{TREE_NAMESPACE}.sections"),
            Some(section_label(&labels.sections, document.sections.len())?),
            false,
            &document.sections,
            |section| entity_row(&section.id, FEM3D_GRANULARITY_SECTION, &fem3d_section_label(section), &labels.section, "beam", false),
            placeholder,
        )?
        .interaction_domain(FEM3D_PLAY_CONTROLLER_ID, FEM3D_INTERACTION_DOMAIN)?
        .selected(marked_ids(&interaction.selected_ids))?
        .highlighted(marked_ids(&interaction.hovered_ids))?
        .build()
}

pub fn render(doc: &Fem3dSnapshot, interaction: &Fem3dInteractionSnapshot, labels: &Fem3dLabels, windows: &TreeWindows<'_>) -> UiAssemblyResult<BuiltNode> {
    build_artifact_tree(doc, interaction, labels, windows)
}
//#endregion 🔖️Render

//#region 🧪️Tests
//#endregion 🧪️Tests
