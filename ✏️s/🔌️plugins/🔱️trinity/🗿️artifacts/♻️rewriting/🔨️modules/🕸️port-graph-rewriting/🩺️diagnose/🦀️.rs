//! 🩺️ Static rule checks reported as codes; wording belongs to the editor.
use std::collections::BTreeMap;

use semio_framework_value_derive::{FromValue, ToValue};

use crate::expression::{finite, Expression, MAXIMUM_DEPTH};
use crate::model::{PatternGraph, Rule};

/// 🚨️ Whether a diagnostic stops a run.
#[derive(Clone, Copy, Debug, PartialEq, Eq, ToValue, FromValue, semio_framework_value_derive::RetireOwned)]
#[value(rename_all = "camelCase")]
pub enum Severity {
    Error,
    Warning,
}

/// 🔖️ What is wrong.
#[derive(Clone, Copy, Debug, PartialEq, Eq, ToValue, FromValue, semio_framework_value_derive::RetireOwned)]
#[value(rename_all = "kebab-case")]
pub enum DiagnosticCode {
    DuplicateId,
    UnknownElement,
    UnknownNode,
    UnknownPort,
    DuplicatePort,
    NonFiniteNumber,
    UnboundVariable,
    DuplicateVariable,
    AssignmentToDeleted,
    ReadOnlyProperty,
    UnboundParameter,
    KindMissing,
    UnconstrainedEnsure,
    InvalidExpression,
    UnknownProperty,
    InvalidFieldValue,
    SelectedMatchInvalid,
}

/// 📋️ One finding and the variable or id it concerns.
#[derive(Clone, Debug, PartialEq, Eq, ToValue, FromValue, semio_framework_value_derive::RetireOwned)]
pub struct Diagnostic {
    pub code: DiagnosticCode,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub element: Option<String>,
    pub severity: Severity,
}

impl Diagnostic {
    pub(crate) fn error(code: DiagnosticCode, element: Option<String>) -> Self {
        Self { code, element, severity: Severity::Error }
    }
}

#[derive(Default)]
struct Report(Vec<Diagnostic>);

impl Report {
    fn add(&mut self, code: DiagnosticCode, element: &str, severity: Severity) {
        let found = Diagnostic { code, element: Some(element.to_string()), severity };
        if !self.0.contains(&found) {
            self.0.push(found);
        }
    }

    fn error(&mut self, code: DiagnosticCode, element: &str) {
        self.add(code, element, Severity::Error);
    }

    fn side<'a>(&mut self, side: &'a PatternGraph, inherited: Option<&'a PatternGraph>, roles: &mut BTreeMap<&'a str, bool>) {
        let mut seen = Vec::new();
        let variables = side.nodes.iter().map(|node| (node.var.as_str(), true)).chain(side.edges.iter().map(|edge| (edge.var.as_str(), false)));
        for (var, is_node) in variables {
            if seen.contains(&var) || *roles.entry(var).or_insert(is_node) != is_node {
                self.error(DiagnosticCode::DuplicateVariable, var);
            }
            seen.push(var);
        }
        for node in &side.nodes {
            if node.ports.iter().enumerate().any(|(index, port)| node.ports[..index].iter().any(|other| other.id == port.id)) {
                self.error(DiagnosticCode::DuplicatePort, &node.var);
            }
        }
        for edge in &side.edges {
            for end in [&edge.source, &edge.target] {
                let declared: Vec<_> = side.nodes.iter().chain(inherited.iter().flat_map(|left| &left.nodes)).filter(|node| node.var == end.node).collect();
                if declared.is_empty() {
                    self.error(DiagnosticCode::UnknownNode, &edge.var);
                } else if end.port.as_ref().is_some_and(|port| !declared.iter().any(|node| node.ports.iter().any(|other| &other.id == port))) {
                    self.error(DiagnosticCode::UnknownPort, &edge.var);
                }
            }
        }
    }

    fn expression(&mut self, expression: &Expression, var: &str, bound: &dyn Fn(&str) -> bool) {
        if expression.depth() > MAXIMUM_DEPTH {
            self.error(DiagnosticCode::InvalidExpression, var);
            return;
        }
        expression.walk(&mut |part| match part {
            Expression::Property { var: read, .. } | Expression::PortProperty { var: read, .. } | Expression::Degree { var: read } if !bound(read) => {
                self.error(DiagnosticCode::UnboundVariable, read);
            }
            Expression::Literal(value) if !finite(value) => self.error(DiagnosticCode::NonFiniteNumber, var),
            _ => {}
        });
    }
}

fn declares(side: &PatternGraph, var: &str) -> bool {
    side.nodes.iter().any(|node| node.var == var) || side.edges.iter().any(|edge| edge.var == var)
}

/// 🔍️ Every static problem of a rule.
#[must_use]
pub fn diagnose(rule: &Rule) -> Vec<Diagnostic> {
    let mut report = Report::default();
    let mut roles = BTreeMap::new();
    report.side(&rule.left, None, &mut roles);
    report.side(&rule.right, None, &mut roles);
    rule.forbidden.iter().for_each(|forbidden| report.side(&forbidden.pattern, Some(&rule.left), &mut roles));
    let bound = |var: &str| declares(&rule.left, var);
    if let Some(condition) = &rule.condition {
        report.expression(condition, "", &bound);
    }
    for forbidden in &rule.forbidden {
        if let Some(condition) = &forbidden.condition {
            report.expression(condition, &forbidden.group, &|var| bound(var) || declares(&forbidden.pattern, var));
        }
    }
    for assignment in &rule.assignments {
        let var = assignment.var.as_str();
        if !declares(&rule.right, var) {
            report.error(if bound(var) { DiagnosticCode::AssignmentToDeleted } else { DiagnosticCode::UnboundVariable }, var);
        }
        if assignment.property == "id" || assignment.property == "kind" {
            report.error(DiagnosticCode::ReadOnlyProperty, var);
        }
        report.expression(&assignment.value, var, &bound);
    }
    for node in rule.right.nodes.iter().filter(|node| !bound(&node.var)) {
        if node.kind.is_none() {
            report.add(DiagnosticCode::KindMissing, &node.var, Severity::Warning);
        }
        if node.ensure && node.kind.is_none() && node.ports.is_empty() && !rule.assignments.iter().any(|assignment| assignment.var == node.var) {
            report.add(DiagnosticCode::UnconstrainedEnsure, &node.var, Severity::Warning);
        }
    }
    for edge in rule.right.edges.iter().filter(|edge| !bound(&edge.var) && edge.kind.is_none()) {
        report.add(DiagnosticCode::KindMissing, &edge.var, Severity::Warning);
    }
    report.0
}
