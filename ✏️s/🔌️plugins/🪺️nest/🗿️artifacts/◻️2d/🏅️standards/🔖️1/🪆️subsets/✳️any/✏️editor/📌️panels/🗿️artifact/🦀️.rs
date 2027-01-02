//! 🗿️ The artifact panel: the tree of parts, stock and placed copies, and the one selection domain they share.

use crate::inferences::linear::Nest2dLinearResult;
use crate::schema::snapshot::{Nest2dInstanceKey, Nest2dLinearElement, Nest2dPlacement, Nest2dSnapshot};
use protocol::{DomainTopology, InteractionTopology};
use semio_plugin::{ActionFactory, GranularityDefinition, HierarchyProvider, HoverSpec, InteractionDefinition, MergeMode, PanelGroup, PanelTabDefinition, PanelTabKind, PanelTreeBuilder, PluginAssemblyError, SelectionMethod, SelectionMode, SelectionSpec, TopologyNode, TreeWindows, UiAssemblyResult, UiText, ViewModel, FRAMEWORK_PANEL_TAB_ARTIFACT_ID, FRAMEWORK_PANEL_TAB_ARTIFACT_LABEL};
use semio_ui_contract::Label;
use semio_ui_locale::{Locale, LocalizedLabel};
use std::collections::{HashMap, HashSet};

/// 🧾️ The body key.
pub const BODY: &str = "nest.nest2d.artifact";
/// 🎛️ The editor's controller id.
pub const CONTROLLER_ID: &str = "s.nest.nest2d@1/*#editor";
/// 🕹️ The one selection domain: placed copies are `copy:partId#copy`, parts `part:id`, stock `stock:id`.
pub const DOMAIN: &str = "nest2d";
/// 🎯️ The granularities of the domain: `(id, English, German, icon)`.
pub const GRANULARITIES: [(&str, &str, &str, &str); 3] = [("instance", "Placed copy", "Platziertes Stück", "box"), ("part", "Part", "Teil", "puzzle"), ("stock", "Stock", "Material", "square")];
const NAMESPACE: &str = "nest-nest2d-artifact";

/// 🧱️ The panel tab.
pub fn definition() -> PanelTabDefinition {
    PanelTabDefinition { kind: PanelTabKind::App(FRAMEWORK_PANEL_TAB_ARTIFACT_ID.into()), label: LocalizedLabel::native(FRAMEWORK_PANEL_TAB_ARTIFACT_LABEL, "Dokument"), group: PanelGroup::Workbench, body_key: Some(BODY.into()), children: Vec::new() }
}

/// 🕹️ Flat, multi-select, shared by the canvas, the tables and the tree.
pub fn interaction() -> InteractionDefinition {
    InteractionDefinition {
        id: DOMAIN.into(),
        label: LocalizedLabel::native("Nesting", "Verschachtelung"),
        granularities: GRANULARITIES.iter().map(|(id, en, de, icon)| GranularityDefinition { id: (*id).into(), label: LocalizedLabel::native(en, de), icon_id: (*icon).into() }).collect(),
        hierarchy: HierarchyProvider::Flat,
        hover: HoverSpec::default(),
        selection: SelectionSpec { modes: vec![SelectionMode::Multiple, SelectionMode::Single], methods: vec![SelectionMethod::Pick], merges: vec![MergeMode::Replace, MergeMode::Additive, MergeMode::Subtractive, MergeMode::Invertive], transitive: false, broadcast: false },
    }
}

/// 🎯️ The granularity of one selection id.
pub fn granularity(id: &str) -> &'static str {
    if id.starts_with("part:") {
        "part"
    } else if id.starts_with("stock:") || crate::scene::contour_handles::parse_target_id(id).is_some() {
        "stock"
    } else {
        "instance"
    }
}

/// 🧹️ Drops outline selections whose stock or authored point disappeared.
pub fn live_outline_targets(document: &Nest2dSnapshot, ids: &[String]) -> Option<Vec<String>> {
    use crate::scene::contour_handles::{anchor_point, parse_target_id};
    if !ids.iter().any(|id| parse_target_id(id).is_some()) { return None; }
    Some(ids.iter().filter(|target| {
        let Some((id, anchor)) = parse_target_id(target) else { return true };
        let Some(stock) = document.stock.iter().find(|stock| stock.id == id) else { return false };
        match &stock.outline {
            crate::schema::snapshot::Nest2dStockOutline::Contour(contour) => anchor_point(contour, anchor).is_some(),
            _ => false,
        }
    }).cloned().collect())
}

fn waiting_copies<'a>(document: &'a Nest2dSnapshot, placements: &'a [Nest2dPlacement]) -> impl Iterator<Item = Nest2dInstanceKey> + 'a {
    let limit = if document.rules.linear.is_some() { 0 } else { semio_s_plugin_nest_engine::planar::compiled::MAX_INSTANCES };
    crate::scene::unplaced_keys_for(document, placements).take(limit)
}

struct WaitingProjection<'a> {
    parts: Vec<(&'a str, u32, usize, Vec<u32>)>,
    total: usize,
}

impl<'a> WaitingProjection<'a> {
    fn new(document: &'a Nest2dSnapshot) -> Self {
        let mut placed = std::collections::BTreeMap::<&str, Vec<u32>>::new();
        for row in &document.placements {
            placed.entry(&row.part_id).or_default().push(row.copy);
        }
        for copies in placed.values_mut() {
            copies.sort_unstable();
            copies.dedup();
        }
        let mut total = 0usize;
        let parts = document.parts.iter().map(|part| {
            let copies = placed.get(part.id.as_str()).map(|copies| {
                let end = copies.partition_point(|copy| *copy < part.quantity);
                copies[..end].to_vec()
            }).unwrap_or_default();
            total = total.saturating_add(part.quantity as usize - copies.len());
            (part.id.as_str(), part.quantity, total, copies)
        }).collect();
        let limit = if document.rules.linear.is_some() { 0 } else { semio_s_plugin_nest_engine::planar::compiled::MAX_INSTANCES };
        Self { parts, total: total.min(limit) }
    }

    fn len(&self) -> usize { self.total }

    fn get(&self, index: usize) -> Option<Nest2dInstanceKey> {
        if index >= self.total { return None; }
        let at = self.parts.partition_point(|part| part.2 <= index);
        let (id, quantity, _, copies) = &self.parts[at];
        let start = if at == 0 { 0 } else { self.parts[at - 1].2 };
        let target = index - start;
        let (mut low, mut high) = (0u64, u64::from(*quantity));
        while low < high {
            let mid = (low + high) / 2;
            let excluded = copies.partition_point(|copy| u64::from(*copy) <= mid);
            if mid as usize + 1 - excluded > target { high = mid; } else { low = mid + 1; }
        }
        Some(Nest2dInstanceKey { part_id: (*id).into(), copy: low as u32 })
    }
}

/// 🧭️ Every selectable id in tree order.
pub fn interaction_topology(document: &Nest2dSnapshot) -> InteractionTopology {
    interaction_topology_with_placements(document, &document.placements)
}

/// 🗂️ Every selectable id in tree order from the displayed placements.
pub fn interaction_topology_with_placements(document: &Nest2dSnapshot, placements: &[Nest2dPlacement]) -> InteractionTopology {
    let node = |id: String| TopologyNode { granularity: granularity(&id).into(), id, parent: None };
    let ordered = document.parts.iter().map(|part| node(format!("part:{}", part.id)))
        .chain(document.stock.iter().map(|stock| node(format!("stock:{}", stock.id))))
        .chain(placements.iter().map(|placement| node(crate::scene::interaction::copy_id(&placement.part_id, placement.copy))))
        .chain(waiting_copies(document, placements).map(|key| node(crate::scene::interaction::copy_id(&key.part_id, key.copy))))
        .chain(document.rules.linear.iter().map(|_| node("linear:target".to_string())))
        .chain(document.rules.linear.iter().flat_map(|linear| linear.elements.iter().map(|element| node(crate::scene::interaction::linear_id(&element.part_id, element.copy)))))
        .collect();
    InteractionTopology { domains: [(DOMAIN.to_string(), DomainTopology { ordered })].into_iter().collect() }
}

fn label(value: impl AsRef<str>) -> UiAssemblyResult<Label> {
    Label::try_from(value.as_ref().to_string()).map_err(|error| PluginAssemblyError::new("ui.document", error))
}

fn item(id: String, name: String, description: String, icon: &str) -> UiAssemblyResult<semio_plugin::BuiltNode> {
    let granularity = granularity(&id);
    let mut node = semio_plugin::tree_item_desc(id, label(name)?, Some(description))?;
    if let semio_plugin::Component::TreeItem(props) = &mut node.component {
        let admit = |value: &str| UiText::try_from_str(value).ok_or_else(|| PluginAssemblyError::new("ui.fixed-capacity", "nest2d artifact tree text admission failed"));
        props.icon = Some(admit(icon)?);
        props.granularity = Some(admit(granularity)?);
    }
    Ok(node)
}

/// 🖼️ Windowed sections, so any number of parts and copies stays responsive.
pub fn render(document: &Nest2dSnapshot, view: &ViewModel) -> UiAssemblyResult<semio_plugin::BuiltNode> {
    render_live(document, view, None)
}

fn linear_states<'a>(linear: Option<&'a Nest2dLinearResult>, visible: &[Nest2dLinearElement]) -> HashMap<(&'a str, u32), Option<f64>> {
    let Some(result) = linear else { return HashMap::new() };
    let visible: HashSet<_> = visible.iter().map(|row| (row.part_id.as_str(), row.copy)).collect();
    let mut states = HashMap::with_capacity(visible.len());
    states.extend(result.unplaced.iter().map(|key| ((key.part_id.as_str(), key.copy), None)).filter(|(key, _)| visible.contains(key)));
    states.extend(result.placements.iter().map(|row| ((row.instance.part_id.as_str(), row.instance.copy), Some(row.distance))).filter(|(key, _)| visible.contains(key)));
    states
}

fn linear_copy_details(element: &Nest2dLinearElement, states: &HashMap<(&str, u32), Option<f64>>, locale: Locale) -> (String, &'static str) {
    let say = |en, de| semio_plugin::surface_name(locale, en, de);
    let mut description = match states.get(&(element.part_id.as_str(), element.copy)) {
        Some(Some(distance)) => format!("{distance:.1} mm"),
        Some(None) => say("Unplaced", "Nicht platziert").to_string(),
        None => say("Waiting", "Wartend").to_string(),
    };
    let icon = if element.pinned_distance.is_some() {
        description.push_str(say(" · pinned", " · fixiert"));
        "pin"
    } else {
        "box"
    };
    (description, icon)
}

/// 🖼️ Renders the tree with the current incremental linear result.
pub fn render_live(document: &Nest2dSnapshot, view: &ViewModel, linear: Option<&crate::inferences::linear::Nest2dLinearResult>) -> UiAssemblyResult<semio_plugin::BuiltNode> {
    let locale = view.locale;
    let say = |en: &'static str, de: &'static str| semio_plugin::surface_name(locale, en, de);
    let windows = TreeWindows::for_body(view, BODY);
    let mut states = None;
    let elements = document.rules.linear.as_ref().map(|plan| plan.elements.as_slice()).unwrap_or_default();
    let waiting = WaitingProjection::new(document);
    let actions = if document.rules.linear.is_some() {
        let arguments = super::inspection::args(&[("field", "linearNewGroup"), ("value", "")])?;
        let action = ActionFactory::new(CONTROLLER_ID).action("change-rules", Some(arguments))?;
        semio_plugin::ui_node_list([semio_plugin::tree_item_with_action("nest-nest2d-artifact.add-linear-group", label(say("Add linear group", "Lineare Gruppe hinzufügen"))?, None, action)].into_iter())?
    } else {
        semio_plugin::ui_node_list([
            semio_plugin::tree_item_with_action("nest-nest2d-artifact.add-part", label(say("Add part", "Teil hinzufügen"))?, None, ActionFactory::new(CONTROLLER_ID).action("add-part", None)?),
            semio_plugin::tree_item_with_action("nest-nest2d-artifact.add-stock", label(say("Add stock", "Material hinzufügen"))?, None, ActionFactory::new(CONTROLLER_ID).action("add-stock", None)?),
        ].into_iter())?
    };
    PanelTreeBuilder::new(NAMESPACE)?
        .section("nest-nest2d-artifact.actions", Some(label(say("Add", "Hinzufügen"))?), true, actions)?
        .window_section_or_placeholder(&windows, "nest-nest2d-artifact.parts", Some(label(say("Parts", "Teile"))?), true, &document.parts, |part| item(format!("part:{}", part.id), part.label.clone().unwrap_or_else(|| part.id.clone()), format!("{} ×", part.quantity), "puzzle"), label(say("No parts yet.", "Noch keine Teile."))?)?
        .window_section_or_placeholder(&windows, "nest-nest2d-artifact.stock", Some(label(say("Stock", "Material"))?), true, &document.stock, |stock| item(format!("stock:{}", stock.id), stock.label.clone().filter(|label| !label.is_empty()).unwrap_or_else(|| stock.id.clone()), format!("{} ×", stock.quantity), "square"), label(say("No stock yet.", "Noch kein Material."))?)?
        .window_section(&windows, "nest-nest2d-artifact.placements", Some(label(say("Placed copies", "Platzierte Stücke"))?), true, &document.placements, |placement| item(crate::scene::interaction::copy_id(&placement.part_id, placement.copy), placement.key().to_string(), format!("{} #{}{}", placement.stock_id, placement.stock_copy + 1, if placement.pinned { say(" · pinned", " · fixiert") } else { "" }), if placement.pinned { "pin" } else { "box" }))?
        .window_indexed_section(&windows, "nest-nest2d-artifact.waiting", Some(label(say("Waiting copies", "Nicht platzierte Stücke"))?), true, waiting.len(), |index| { let key = waiting.get(index).expect("window index is in bounds"); item(crate::scene::interaction::copy_id(&key.part_id, key.copy), format!("{} · {}", key.part_id, u64::from(key.copy) + 1), if document.waiting_reservations.binary_search(&key).is_ok() { say("Reserved", "Fixiert").to_string() } else { String::new() }, if document.waiting_reservations.binary_search(&key).is_ok() { "pin" } else { "box" }) })?
        .window_section(&windows, "nest-nest2d-artifact.linear-target", Some(label(say("Linear target", "Lineares Ziel"))?), true, document.rules.linear.as_slice(), |_| item("linear:target".to_string(), say("Target curve", "Zielkurve").to_string(), String::new(), "route"))?
        .window_indexed_section(&windows, "nest-nest2d-artifact.linear", Some(label(say("Linear copies", "Lineare Stücke"))?), true, elements.len(), |index| {
            let element = &elements[index];
            let visible = &elements[index..(index + semio_ui_contract::UI_BUILT_CHILDREN_MAX).min(elements.len())];
            let (description, icon) = linear_copy_details(element, states.get_or_insert_with(|| linear_states(linear, visible)), locale);
            item(crate::scene::interaction::linear_id(&element.part_id, element.copy), format!("{}#{}", element.part_id, element.copy), description, icon)
        })?
        .interaction_domain(CONTROLLER_ID, DOMAIN)?
        .build()
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
