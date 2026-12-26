//! 🔍️ Trinity Rewriting app — Inspection panel of the selected rule element, graph element or match.

use crate::editor::rewriting::messages::Message;
use crate::editor::rewriting::outcome::diagnostic_words;
use crate::editor::rewriting::rule_views::role_mark;
use crate::editor::rewriting::ui::{button, field, line};
use crate::standards::v1::subsets::any::schema::rule::{Rule, RuleNode, RulePort, RulePortDirection, RulePortRole, RuleRole};
use semio_plugin::{BuiltNode, HasBase, Locale, PanelTreeBuilder, UiAssemblyResult};
use semio_s_artifact_stdio_semio_graph::schema::snapshot::SemioGraphSnapshot;
use semio_s_trinity_port_graph_rewriting::{Diagnostic, Match};
use semio_ui_contract::InputKind;

/// 🧾️ What the panel describes: the rule selection first, then the graph selection, then the selected match.
pub struct Inspected<'a> {
    pub rule: &'a Rule,
    pub rule_selection: &'a [String],
    pub graph: &'a SemioGraphSnapshot,
    pub graph_selection: &'a [String],
    pub selected_match: Option<&'a Match>,
    pub warnings: &'a [Diagnostic],
}

/// 🔢️ How many ports of a node get their own settings; the panel's node budget holds no more.
const DETAILED_PORTS: usize = 6;

struct Rows {
    nodes: Vec<BuiltNode>,
    next: usize,
    ports: Vec<(String, Vec<BuiltNode>)>,
}

impl Rows {
    fn id(&mut self) -> String {
        self.next += 1;
        format!("trinity-inspector.{}", self.next)
    }

    fn text(&mut self, value: &str) -> UiAssemblyResult<()> {
        let id = self.id();
        self.nodes.push(semio_plugin::tree_item(id, crate::editor::rewriting::ui::ui_label(value)?)?);
        Ok(())
    }

    fn control(&mut self, label: &str, control: impl FnOnce(&str) -> UiAssemblyResult<BuiltNode>) -> UiAssemblyResult<()> {
        let row = self.id();
        let child = control(&format!("{row}.control"))?;
        let builder = semio_ui_contract::tree_item(crate::editor::rewriting::ui::ui_label(label)?).try_id(&row).map_err(|_| crate::editor::rewriting::ui::capacity("inspector row id"))?;
        let builder = semio_plugin::HasChildren::try_child(builder, child).map_err(|_| crate::editor::rewriting::ui::capacity("inspector row child"))?;
        self.nodes.push(semio_plugin::Buildable::try_build(builder).map_err(|_| crate::editor::rewriting::ui::capacity("inspector row"))?);
        Ok(())
    }
}

fn condition_rows(rows: &mut Rows, rule: &Rule, warnings: &[Diagnostic], locale: Locale) -> UiAssemblyResult<()> {
    let condition = rule.condition.clone().unwrap_or_default();
    rows.control(Message::Condition.text(locale), |id| field(id, Message::Condition.text(locale), &condition, InputKind::Text, "setCondition", &[]))?;
    if !condition.trim().is_empty() {
        if let Some(mark) = crate::editor::rewriting::expression_editor::marked(&condition) {
            rows.text(&Message::ExpressionAt.fill(locale, &[&mark]))?;
        }
    }
    rows.control(Message::EditExpression.text(locale), |id| button(id, Message::EditExpression.text(locale), "pencil", true, "editExpression", &[]))?;
    let diagnostics = match semio_s_artifact_trinity_rewriting_inferences::compile_rule(rule) {
        Ok(compiled) => semio_s_trinity_port_graph_rewriting::diagnose(&compiled),
        Err(diagnostics) => diagnostics,
    };
    for diagnostic in diagnostics.into_iter().chain(warnings.iter().filter(|warning| warning.element.is_none()).cloned()) {
        rows.text(&diagnostic_words(&diagnostic, locale))?;
    }
    Ok(())
}

fn rule_element(rows: &mut Rows, rule: &Rule, var: &str, warnings: &[Diagnostic], locale: Locale) -> UiAssemblyResult<()> {
    let node = rule.node(var);
    let edge = rule.edge(var);
    let Some(role) = node.map(|node| node.role).or_else(|| edge.map(|edge| edge.role)) else { return Ok(()) };
    let kind = node.and_then(|node| node.kind.clone()).or_else(|| edge.and_then(|edge| edge.kind.clone())).unwrap_or_default();
    rows.control(Message::Name.text(locale), |id| field(id, Message::Name.text(locale), var, InputKind::Text, "renameVariable", &[("var", var)]))?;
    rows.control(Message::Kind.text(locale), |id| field(id, Message::Kind.text(locale), &kind, InputKind::Text, "changeKind", &[("ids", var)]))?;
    rows.text(&format!("{}: {}", Message::Role.text(locale), role_mark(role).1.text(locale)))?;
    if role == RuleRole::Preserve {
        let after = node.and_then(|node| node.new_kind.clone()).or_else(|| edge.and_then(|edge| edge.new_kind.clone())).unwrap_or_default();
        rows.control(Message::NewKind.text(locale), |id| field(id, Message::NewKind.text(locale), &after, InputKind::Text, "changeKind", &[("ids", var), ("after", "true")]))?;
    }
    if let Some(node) = node {
        for port in node.ports.iter().take(DETAILED_PORTS) {
            port_section(rows, node, port, locale)?;
        }
        if node.ports.len() > DETAILED_PORTS {
            rows.text(&Message::MorePorts.fill(locale, &[&(node.ports.len() - DETAILED_PORTS).to_string()]))?;
        }
        for (direction, message) in [("in", Message::PortIn), ("out", Message::PortOut), ("undirected", Message::PortUndirected)] {
            let label = format!("{} ({})", Message::AddPort.text(locale), message.text(locale));
            rows.control(&label, |id| field(id, &label, "", InputKind::Text, "addPort", &[("var", var), ("direction", direction)]))?;
        }
    }
    if edge.is_some() {
        let directed = edge.is_some_and(|edge| edge.directed);
        rows.control(Message::Directed.text(locale), |id| button(id, Message::Directed.text(locale), if directed { "check" } else { "minus" }, true, "toggleDirected", &[("var", var)]))?;
    }
    if role == RuleRole::Create {
        let ensure = node.map(|node| node.ensure).or_else(|| edge.map(|edge| edge.ensure)).unwrap_or(false);
        rows.control(Message::Ensure.text(locale), |id| button(id, Message::Ensure.text(locale), if ensure { "check" } else { "minus" }, true, "toggleEnsure", &[("var", var)]))?;
    }
    for assignment in rule.assignments.iter().filter(|assignment| assignment.var == var) {
        let label = format!("{}.{} = {}", var, assignment.property, assignment.expression);
        rows.control(&label, |id| button(id, Message::RemoveAssignment.text(locale), "trash", true, "removeAssignment", &[("var", var), ("property", &assignment.property)]))?;
        if let Some(mark) = crate::editor::rewriting::expression_editor::marked(&assignment.expression) {
            rows.text(&Message::ExpressionAt.fill(locale, &[&mark]))?;
        }
        rows.control(&format!("{} {}", Message::EditExpression.text(locale), assignment.property), |id| button(id, Message::EditExpression.text(locale), "pencil", true, "editExpression", &[("var", var), ("property", &assignment.property)]))?;
    }
    if role == RuleRole::Forbid {
        let group = node.map(|node| node.group.clone()).unwrap_or_else(|| edge.and_then(|edge| edge.group.clone())).unwrap_or_default();
        let condition = rule.group_condition(&group).unwrap_or_default();
        let label = Message::GroupCondition.fill(locale, &[&group]);
        rows.control(&label, |id| field(id, &label, condition, InputKind::Text, "setCondition", &[("group", &group)]))?;
        if let Some(mark) = crate::editor::rewriting::expression_editor::marked(condition) {
            rows.text(&Message::ExpressionAt.fill(locale, &[&mark]))?;
        }
        rows.control(&format!("{} {group}", Message::EditExpression.text(locale)), |id| button(id, Message::EditExpression.text(locale), "pencil", true, "editExpression", &[("group", &group)]))?;
    }
    for warning in warnings.iter().filter(|warning| warning.element.as_deref() == Some(var)) {
        rows.text(&diagnostic_words(warning, locale))?;
    }
    rows.control(Message::AddAssignment.text(locale), |id| field(id, Message::AddAssignment.text(locale), "", InputKind::Text, "setAssignment", &[("var", var)]))
}

fn port_section(rows: &mut Rows, node: &RuleNode, port: &RulePort, locale: Locale) -> UiAssemblyResult<()> {
    let outer = std::mem::take(&mut rows.nodes);
    let (var, id) = (node.var.as_str(), port.id.as_str());
    let (kept, matched) = (node.role == RuleRole::Preserve, node.role != RuleRole::Create);
    let text = |rows: &mut Rows, message: Message, value: Option<&str>, name: &'static str| {
        rows.control(message.text(locale), |control| field(control, message.text(locale), value.unwrap_or_default(), InputKind::Text, "setPort", &[("var", var), ("port", id), ("field", name)]))
    };
    let toggle = |rows: &mut Rows, message: Message, set: bool, name: &'static str| {
        rows.control(message.text(locale), |control| button(control, message.text(locale), if set { "check" } else { "minus" }, true, "setPort", &[("var", var), ("port", id), ("field", name), ("value", if set { "false" } else { "true" })]))
    };
    text(rows, Message::PortKind, port.kind.as_deref(), "kind")?;
    if kept {
        let (current, next) = match port.role {
            None => (Message::PortStays, "delete"),
            Some(RulePortRole::Delete) => (Message::PortRemoved, "create"),
            Some(RulePortRole::Create) => (Message::PortAdded, "preserve"),
        };
        if port.role.is_none() {
            text(rows, Message::PortNewKind, port.new_kind.as_deref(), "newKind")?;
        }
        let label = Message::PortAfterStep.fill(locale, &[current.text(locale)]);
        rows.control(&label, |control| button(control, &label, "arrow-right", true, "setPort", &[("var", var), ("port", id), ("field", "role"), ("value", next)]))?;
    }
    if matched {
        toggle(rows, Message::AnyPort, port.is_any(), "any")?;
        toggle(rows, Message::FreePort, port.is_free(), "free")?;
    }
    rows.control(Message::RemovePort.text(locale), |control| button(control, Message::RemovePort.text(locale), "trash", true, "removePort", &[("var", var), ("port", id)]))?;
    let direction = match port.direction {
        Some(RulePortDirection::In) => Message::PortIn,
        Some(RulePortDirection::Out) => Message::PortOut,
        _ => Message::PortUndirected,
    };
    let items = std::mem::replace(&mut rows.nodes, outer);
    rows.ports.push((format!("{} {id} ({})", Message::Ports.text(locale), direction.text(locale)), items));
    Ok(())
}

fn graph_element(rows: &mut Rows, graph: &SemioGraphSnapshot, id: &str, locale: Locale) -> UiAssemblyResult<()> {
    let node = graph.nodes.iter().find(|node| node.id.value == id);
    let edge = graph.edges.iter().find(|edge| edge.id.value == id);
    let Some((name, kind, properties)) = node.map(|node| (node.label.as_str(), node.kind.as_str(), &node.properties)).or_else(|| edge.map(|edge| (edge.id.value.as_str(), edge.kind.as_str(), &edge.properties))) else { return Ok(()) };
    rows.text(&format!("{}: {name}", Message::Name.text(locale)))?;
    rows.text(&format!("{}: {kind}", Message::Kind.text(locale)))?;
    for port in node.iter().flat_map(|node| &node.ports) {
        rows.text(&format!("{}: {} {}", Message::Ports.text(locale), port.name, port.category))?;
    }
    for entry in properties {
        rows.text(&format!("{}: {} = {}", Message::Properties.text(locale), entry.key, crate::editor::rewriting::modes::edit::windows::parameters::value_text(&crate::editor::rewriting::preview::working_graph::property_value(&entry.value))))?;
    }
    Ok(())
}

/// 🖼️ The panel body.
pub fn render(inspected: &Inspected<'_>, locale: Locale) -> UiAssemblyResult<BuiltNode> {
    let mut rows = Rows { nodes: Vec::new(), next: 0, ports: Vec::new() };
    if let [var] = inspected.rule_selection {
        rule_element(&mut rows, inspected.rule, var, inspected.warnings, locale)?;
    } else if let [id] = inspected.graph_selection {
        graph_element(&mut rows, inspected.graph, id, locale)?;
    } else if let Some(several) = [inspected.rule_selection.len(), inspected.graph_selection.len()].into_iter().find(|count| *count > 1) {
        rows.text(&Message::SeveralSelected.fill(locale, &[&several.to_string()]))?;
    } else if let Some(found) = inspected.selected_match {
        for (var, id) in found.nodes.iter().chain(&found.edges) {
            rows.text(&format!("{}: {var} = {id}", Message::Match.text(locale)))?;
        }
    }
    if rows.nodes.is_empty() {
        rows.text(Message::SelectPrompt.text(locale))?;
    }
    condition_rows(&mut rows, inspected.rule, inspected.warnings, locale)?;
    let items = semio_plugin::ui_node_list(rows.nodes.into_iter().map(Ok))?;
    let mut tree = PanelTreeBuilder::new("trinity-inspector")?.section("trinity-inspector.selection", Some(crate::editor::rewriting::ui::ui_label(Message::Selection.text(locale))?), true, items)?;
    for (index, (label, nodes)) in rows.ports.into_iter().enumerate() {
        let items = semio_plugin::ui_node_list(nodes.into_iter().map(Ok))?;
        tree = tree.section(&format!("trinity-inspector.port.{index}"), Some(crate::editor::rewriting::ui::ui_label(label)?), true, items)?;
    }
    tree.build()
}
