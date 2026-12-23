//! 🧰️ `RewriteRuleMutation` support: the diff builders and base accessors its mutation leaves call, hosted below the leaves so that no leaf has to import the aggregate module.

/// 🔢️ A canvas offset as a label shows it: two decimals at most, trailing zeros dropped, `(en, de)`.
pub fn offset_text(value: f64) -> (String, String) {
    let rounded = (value * 100.0).round() / 100.0;
    let text = format!("{:.2}", if rounded == 0.0 { 0.0 } else { rounded });
    let en = text.trim_end_matches('0').trim_end_matches('.').to_string();
    let de = en.replace('.', ",");
    (en, de)
}

use crate::standards::v1::subsets::any::schema::rule::{edge_role_fits, is_identifier, Keyed, Rule, RuleAssignment, RuleEdge, RuleEndpoint, RuleNode};
use semio_s_artifact_trinity_jack::standards::v1::subsets::any::schema::lexer::{lex_spanned, Token};

/// 🚫️ Why `var` cannot name an element.
pub fn variable_fault(var: &str) -> Option<String> {
    (!is_identifier(var)).then(|| format!("\"{var}\" is not a variable name."))
}

/// 🚷️ Why `property` cannot name a property or parameter.
pub fn property_fault(property: &str) -> Option<String> {
    (!is_identifier(property)).then(|| format!("\"{property}\" is not a property name."))
}

/// 🩻️ Why a node record is malformed on its own.
pub fn node_fault(node: &RuleNode) -> Option<String> {
    if let Some(fault) = variable_fault(&node.var) {
        return Some(fault);
    }
    node.ports.iter().enumerate().find_map(|(at, port)| (port.id.is_empty() || node.ports[..at].iter().any(|other| other.id == port.id)).then(|| format!("Rule node \"{}\" needs distinct, non-empty port ids.", node.var)))
}

/// 🕸️ The edges that start or end at node `var`.
pub fn incident_edges<'a>(rule: &'a Rule, var: &str) -> Vec<&'a RuleEdge> {
    rule.edges.iter().filter(|edge| edge.source.node == var || edge.target.node == var).collect()
}

fn has_port(node: &RuleNode, end: &RuleEndpoint) -> bool {
    end.port.as_ref().is_none_or(|port| node.ports.iter().any(|candidate| &candidate.id == port))
}

/// 🪫️ The refusal of an edge that would dangle or contradict the role of an end.
pub fn edge_fault(rule: &Rule, edge: &RuleEdge) -> Option<(&'static str, String)> {
    let (Some(source), Some(target)) = (rule.node(&edge.source.node), rule.node(&edge.target.node)) else {
        return Some(("mutation.target-missing", format!("Rule edge \"{}\" would dangle: \"{}\" or \"{}\" is no node of the rule.", edge.var, edge.source.node, edge.target.node)));
    };
    if !has_port(source, &edge.source) || !has_port(target, &edge.target) {
        return Some(("mutation.target-missing", format!("Rule edge \"{}\" would dangle: an end names a port its node does not have.", edge.var)));
    }
    (!edge_role_fits(edge, source, target)).then(|| ("mutation.invariant", format!("The role of rule edge \"{}\" contradicts the roles of its ends.", edge.var)))
}

/// 🪤️ The refusal of a changed node that would leave one of its edges dangling or contradicting it.
pub fn incidence_fault(rule: &Rule, node: &RuleNode) -> Option<(&'static str, String)> {
    for edge in incident_edges(rule, &node.var) {
        for (end, other) in [(&edge.source, &edge.target), (&edge.target, &edge.source)] {
            if end.node == node.var && !has_port(node, end) {
                return Some(("mutation.target-referenced", format!("Rule edge \"{}\" still uses a port of \"{}\" that the change removes.", edge.var, node.var)));
            }
            if end.node == node.var {
                let Some(peer) = (if other.node == node.var { Some(node) } else { rule.node(&other.node) }) else { continue };
                if !edge_role_fits(edge, node, peer) {
                    return Some(("mutation.invariant", format!("The role of rule node \"{}\" would contradict the role of edge \"{}\".", node.var, edge.var)));
                }
            }
        }
    }
    None
}

/// 🧹️ The delta that removes every assignment of the listed variables, `None` when there is none.
pub fn remove_assignments(rule: &Rule, variables: &[&str]) -> Option<replication::MapDelta<RuleAssignment>> {
    let mut delta = replication::MapDelta::default();
    for assignment in rule.assignments.iter().filter(|assignment| variables.contains(&assignment.var.as_str())) {
        delta.absorb(replication::MapDelta::remove(assignment.key()));
    }
    (!delta.is_empty()).then_some(delta)
}

/// 🔁️ Expression text with every `from.property` reference renamed to `to.property`; strings and `$parameters` stay.
pub fn rename_references(text: &str, from: &str, to: &str) -> String {
    let tokens = lex_spanned(text, true).unwrap_or_default();
    let mut renamed = String::new();
    let mut copied = 0;
    for (at, pair) in tokens.windows(2).enumerate() {
        let parameter = at > 0 && matches!(&tokens[at - 1].token, Token::Ident(sign) if sign == "$");
        if !parameter && pair[1].token == Token::Dot && matches!(&pair[0].token, Token::Ident(name) if name == from) {
            renamed.push_str(&text[copied..pair[0].start]);
            renamed.push_str(to);
            copied = pair[0].end;
        }
    }
    renamed.push_str(&text[copied..]);
    renamed
}

/// 📌️ Whether the condition or an assignment expression refers to `var`.
pub fn mentions(rule: &Rule, var: &str) -> bool {
    rule.condition.iter().map(String::as_str).chain(rule.assignments.iter().map(|assignment| assignment.expression.as_str())).any(|text| rename_references(text, var, "") != text)
}
