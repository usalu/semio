//! 🧮️ The draft of a condition or assignment expression while it is typed. Local to the instance: the preview follows the last
//! text that parses, and only committing writes the rule.

use std::borrow::Cow;

use crate::standards::v1::subsets::any::schema::rule::{put_keyed, Rule, RuleGroup, RuleNode};
use semio_s_artifact_stdio_semio_graph::schema::snapshot::SemioGraphSnapshot;
use semio_s_trinity_rewriting_expression::{suggest, tokens, Parameter, Port, Scope, SuggestionKind, TokenKind, Variable};

/// 🎯️ Which expression of the rule is being edited.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum ExpressionTarget {
    #[default]
    Condition,
    Assignment {
        var: String,
        property: String,
    },
    GroupCondition {
        group: String,
    },
}

impl ExpressionTarget {
    /// 🔤️ The committed text of the target in `rule`.
    pub fn committed<'a>(&self, rule: &'a Rule) -> &'a str {
        match self {
            Self::Condition => rule.condition.as_deref().unwrap_or_default(),
            Self::Assignment { var, property } => rule.assignments.iter().find(|assignment| &assignment.var == var && &assignment.property == property).map_or("", |assignment| assignment.expression.as_str()),
            Self::GroupCondition { group } => rule.group_condition(group).unwrap_or_default(),
        }
    }
}

/// ✍️ Text in progress.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Draft {
    pub target: ExpressionTarget,
    pub text: Option<String>,
    pub readable: Option<String>,
    pub cursor: (u32, u32),
}

/// 🩺️ Where the text stops parsing, as byte offsets; `None` for text that parses or an empty condition.
pub fn error_span(text: &str) -> Option<(usize, usize)> {
    if text.trim().is_empty() {
        return None;
    }
    semio_s_trinity_rewriting_expression::parse(text).err().map(|error| (error.start, error.end))
}

/// 🎨️ The highlighting spans of the text, also while it is unfinished.
pub fn tokens_json(text: &str) -> String {
    let spans = tokens(text).into_iter().map(|span| {
        let class = match span.kind {
            TokenKind::Number => "number",
            TokenKind::Text => "string",
            TokenKind::Keyword => "keyword",
            TokenKind::Operator => "operator",
            TokenKind::Punctuation => "punctuation",
            TokenKind::Variable => "variable",
            TokenKind::Property => "property",
            TokenKind::Parameter => "parameter",
            TokenKind::Function => "function",
            TokenKind::Invalid => "error",
        };
        semio_framework_pack_json::json!({ "start": span.start, "end": span.end, "class": class })
    });
    semio_framework_pack_json::to_string(&semio_framework_pack_json::Value::Array(spans.collect()))
}

/// 🔭️ What an expression of the rule may name: its variables with the properties their kind has in the working graph, and its
/// parameters.
pub fn scope(rule: &Rule, graph: &SemioGraphSnapshot) -> Scope {
    let properties = |kind: Option<&str>, edge: bool| {
        let held = |entries: &[semio_s_artifact_stdio_semio_value_model::schema::snapshot::SemioValueEntry]| entries.iter().map(|entry| entry.key.clone()).collect::<Vec<_>>();
        let mut found: std::collections::BTreeSet<String> = if edge {
            graph.edges.iter().filter(|element| kind.is_none_or(|kind| element.kind == kind)).flat_map(|element| held(&element.properties)).collect()
        } else {
            graph.nodes.iter().filter(|element| kind.is_none_or(|kind| element.kind == kind)).flat_map(|element| held(&element.properties)).collect()
        };
        if !edge {
            found.extend(["name", "x", "y", "width", "height"].map(str::to_owned));
        }
        found.into_iter().collect()
    };
    let ports = |node: &RuleNode| {
        let kind = node.kind.as_deref();
        let mut found: std::collections::BTreeMap<String, std::collections::BTreeSet<String>> = node.ports.iter().map(|port| (port.id.clone(), Default::default())).collect();
        for port in graph.nodes.iter().filter(|node| kind.is_none_or(|kind| node.kind == kind)).flat_map(|node| &node.ports) {
            found.entry(port.name.clone()).or_default().extend(port.properties.iter().map(|entry| entry.key.clone()));
        }
        found.into_iter().map(|(name, properties)| Port { name, properties: properties.into_iter().collect() }).collect()
    };
    let variable = |name: &str, kind: &Option<String>, edge: bool, ports: Vec<Port>| Variable { name: name.to_owned(), kind: kind.clone(), edge, properties: properties(kind.as_deref(), edge), ports };
    Scope {
        variables: rule.nodes.iter().map(|node| variable(&node.var, &node.kind, false, ports(node))).chain(rule.edges.iter().map(|edge| variable(&edge.var, &edge.kind, true, Vec::new()))).collect(),
        parameters: rule.parameters.iter().map(|parameter| Parameter { name: parameter.name.clone(), kind: None }).collect(),
    }
}

/// 💡️ The completions at the cursor, in the shape the text editor surface reads.
pub fn completions_json(text: &str, cursor: usize, scope: &Scope) -> String {
    let found = suggest(text, cursor, scope).into_iter().filter(|suggestion| suggestion.kind != SuggestionKind::Property || crate::standards::v1::subsets::any::schema::rule::is_identifier(&suggestion.label)).map(|suggestion| {
        let kind = match suggestion.kind {
            SuggestionKind::Variable => "variable",
            SuggestionKind::Property => "property",
            SuggestionKind::Parameter => "parameter",
            SuggestionKind::Function => "function",
            SuggestionKind::Keyword => "keyword",
            SuggestionKind::Operator => "operator",
        };
        semio_framework_pack_json::json!({ "label": suggestion.label, "kind": kind, "insertText": suggestion.insert, "detail": suggestion.detail.unwrap_or_default() })
    });
    semio_framework_pack_json::to_string(&semio_framework_pack_json::Value::Array(found.collect()))
}

/// 📍️ The text with the unreadable part bracketed, for surfaces that cannot underline.
pub fn marked(text: &str) -> Option<String> {
    let (start, end) = error_span(text)?;
    let floor = |mut at: usize| {
        at = at.min(text.len());
        while !text.is_char_boundary(at) {
            at -= 1;
        }
        at
    };
    let (start, end) = (floor(start), floor(end));
    Some(format!("{}⟦{}⟧{}", &text[..start], &text[start..end.max(start)], &text[end.max(start)..]))
}

impl Draft {
    /// 🆕️ Starts editing `target`.
    pub fn of(target: ExpressionTarget) -> Self {
        Self { target, ..Self::default() }
    }

    /// 🔤️ What the editor shows.
    pub fn shown<'a>(&'a self, rule: &'a Rule) -> &'a str {
        self.text.as_deref().unwrap_or_else(|| self.target.committed(rule))
    }

    /// ⌨️ Takes a new text; text that parses becomes the one the preview runs.
    pub fn type_text(&mut self, text: String) {
        if error_span(&text).is_none() {
            self.readable = Some(text.clone());
        }
        self.text = Some(text);
    }

    /// 👁️ The rule the preview runs: the committed one with the last readable draft in place.
    pub fn preview_rule<'a>(&self, rule: &'a Rule) -> Cow<'a, Rule> {
        let Some(readable) = self.readable.as_ref() else { return Cow::Borrowed(rule) };
        let mut next = rule.clone();
        match &self.target {
            ExpressionTarget::Condition => next.condition = (!readable.trim().is_empty()).then(|| readable.clone()),
            ExpressionTarget::Assignment { var, property } => {
                for assignment in next.assignments.iter_mut().filter(|assignment| &assignment.var == var && &assignment.property == property) {
                    assignment.expression.clone_from(readable);
                }
            }
            ExpressionTarget::GroupCondition { group } => {
                next.groups.retain(|entry| &entry.name != group);
                if !readable.trim().is_empty() {
                    put_keyed(&mut next.groups, RuleGroup { name: group.clone(), condition: Some(readable.clone()) });
                }
            }
        }
        Cow::Owned(next)
    }
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
