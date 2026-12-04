//! 🔁️ The reversible SpreadsheetML workbook calculation properties edit.

use super::{plan_inverse, plan_outcome, root_edits_diff, XlsxDiff, XlsxMutation, XlsxPlan, XlsxSnapshot, XmlAttr, XmlNode};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::{expanded_element_name, namespace_scope, SML_NS, SML_NS_STRICT};
use semio_s_artifact_stdio_xml::schema::diff::{XmlChildAdded, XmlChildModified, XmlChildrenDiff, XmlElementDiff, XmlNodeDiff};
use semio_s_artifact_stdio_xlsx_base_retained_calculation::{
    draft_source::{CalculationMutationFields, CalculationMutationSource},
    CalculationInverse,
};

#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase")]
pub struct SetCalculationProperties {
    pub part_path: String,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub node: Option<XmlNode>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub index: Option<usize>,
}

impl CalculationMutationSource for XlsxMutation {
    fn calculation_fields(&self) -> Option<CalculationMutationFields<'_>> {
        let Self::SetCalculationProperties(operation) = self else { return None; };
        Some(CalculationMutationFields {
            path: &operation.part_path, node: operation.node.as_ref(), index: operation.index,
        })
    }
}

impl CalculationInverse for XlsxMutation {
    fn inverse_calculation(part_path: String, node: Option<XmlNode>, index: Option<usize>) -> Self {
        Self::SetCalculationProperties(SetCalculationProperties { part_path, node, index })
    }
}

struct CalculationProperties<'a> {
    workbook_name: &'a str,
    stored_path: &'a str,
    namespace: String,
    scope: Vec<(String, String)>,
    existing: Option<(usize, &'a XmlNode)>,
    insertion: usize,
    child_count: usize,
}

fn properties<'a>(snapshot: &'a XlsxSnapshot, part_path: &str) -> Result<CalculationProperties<'a>, String> {
    if snapshot.workbook_part_path().as_deref() != Some(part_path) {
        return Err("calculation properties require the workbook part".into());
    }
    let part = snapshot.xml_part(part_path).ok_or("missing workbook element")?;
    let Some(root @ XmlNode::Element { name, children, .. }) = part.document.root.as_ref() else {
        return Err("missing workbook element".into());
    };
    let scope = namespace_scope(&[], root);
    let (namespace, local) = expanded_element_name(name, &scope)?;
    if local != "workbook" || ![SML_NS, SML_NS_STRICT].contains(&namespace.as_str()) {
        return Err("invalid workbook element".into());
    }
    let mut existing = None;
    let mut insertion = children.len();
    for (index, node) in children.iter().enumerate() {
        let XmlNode::Element { name, .. } = node else { continue };
        let (uri, local) = expanded_element_name(name, &namespace_scope(&scope, node))?;
        if uri != namespace {
            continue;
        }
        match local.as_str() {
            "calcPr" => {
                if existing.replace((index, node)).is_some() {
                    return Err("duplicate workbook calculation properties".into());
                }
            }
            "oleSize" | "customWorkbookViews" | "pivotCaches" | "smartTagPr" | "smartTagTypes" | "webPublishing" | "fileRecoveryPr" | "webPublishObjects" | "extLst" => insertion = insertion.min(index),
            _ => {}
        }
    }
    Ok(CalculationProperties { workbook_name: name, stored_path: &part.path, namespace, scope, existing, insertion, child_count: children.len() })
}

/// 🔄️ Requests calculation on open while respecting a workbook's manual mode.
pub fn plan_full_calculation_on_load(snapshot: &XlsxSnapshot) -> Result<Option<XlsxMutation>, String> {
    plan_full_calculation(snapshot, false).map(|edit| edit.map(XlsxMutation::SetCalculationProperties))
}

/// 🧮️ Requests full calculation for invalidated array results without changing calculation mode.
pub fn plan_array_calculation_on_load(snapshot: &XlsxSnapshot) -> Result<Option<XlsxMutation>, String> {
    plan_full_calculation(snapshot, true).map(|edit| edit.map(XlsxMutation::SetCalculationProperties))
}

pub(super) fn plan_full_calculation(snapshot: &XlsxSnapshot, arrays_invalidated: bool) -> Result<Option<SetCalculationProperties>, String> {
    let part_path = snapshot.workbook_part_path().ok_or("missing workbook relationship")?;
    let properties = properties(snapshot, &part_path)?;
    let mut node = properties.existing.map(|(_, node)| node.clone()).unwrap_or_else(|| {
        let name = properties.workbook_name.split_once(':').map_or_else(|| "calcPr".into(), |(prefix, _)| format!("{prefix}:calcPr"));
        XmlNode::Element { name, attrs: Vec::new(), children: Vec::new() }
    });
    let XmlNode::Element { attrs, .. } = &mut node else { return Err("invalid workbook calculation properties".into()) };
    if !arrays_invalidated && attrs.iter().any(|attr| attr.name == "calcMode" && attr.value == "manual") {
        return Ok(None);
    }
    match attrs.iter_mut().find(|attr| attr.name == "fullCalcOnLoad") {
        Some(attr) if matches!(attr.value.as_str(), "1" | "true") => return Ok(None),
        Some(attr) => attr.value = "1".into(),
        None => attrs.push(XmlAttr { name: "fullCalcOnLoad".into(), value: "1".into() }),
    }
    Ok(Some(SetCalculationProperties { part_path, node: Some(node), index: None }))
}

impl SetCalculationProperties {
    pub(super) fn plan(&self, snapshot: &XlsxSnapshot, include_inverse: bool) -> Result<XlsxPlan, String> {
        let properties = properties(snapshot, &self.part_path)?;
        if let Some(node) = &self.node {
            let XmlNode::Element { name, .. } = node else { return Err("expected a workbook calculation properties element".into()) };
            if expanded_element_name(name, &namespace_scope(&properties.scope, node))? != (properties.namespace, "calcPr".into()) {
                return Err("expected a workbook calculation properties element".into());
            }
        }
        let previous = properties.existing;
        let children = match (previous, &self.node) {
            (Some((_, current)), Some(node)) if current == node => None,
            (Some((index, _)), Some(node)) => Some(XmlChildrenDiff {
                modified: vec![XmlChildModified { index, diff: XmlNodeDiff::Replace { node: Some(node.clone()) } }],
                ..Default::default()
            }),
            (Some((index, _)), None) => Some(XmlChildrenDiff { removed: vec![index], ..Default::default() }),
            (None, Some(node)) => {
                let index = self.index.unwrap_or(properties.insertion);
                if index > properties.child_count {
                    return Err("workbook calculation properties position is out of bounds".into());
                }
                Some(XmlChildrenDiff { added: vec![XmlChildAdded { index, item: node.clone() }], ..Default::default() })
            }
            (None, None) => None,
        };
        let Some(children) = children else { return Ok(XlsxPlan { diff: XlsxDiff::default(), inverse: Vec::new() }) };
        let root = XmlNodeDiff::Element(XmlElementDiff { children: Some(children), ..Default::default() });
        let inverse = include_inverse.then(|| XlsxMutation::SetCalculationProperties(Self { part_path: self.part_path.clone(), node: previous.map(|(_, node)| node.clone()), index: previous.map(|(index, _)| index) }));
        Ok(XlsxPlan { diff: root_edits_diff(vec![(properties.stored_path.to_owned(), root)]), inverse: inverse.into_iter().collect() })
    }
}

impl protocol::MutationKind<XlsxSnapshot, XlsxMutation> for SetCalculationProperties {
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "set", entity: "calculation-properties", kind: "set-calculation-properties", record: "SetCalculationProperties" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native("Set calculation properties", "Berechnungseigenschaften setzen")
    }

    fn target(&self) -> Vec<String> {
        ["xmlParts", &self.part_path, "document", "calcPr"].map(str::to_string).to_vec()
    }
}

impl protocol::ColdMutationKind<XlsxSnapshot, XlsxMutation> for SetCalculationProperties {
    fn diff(&self, snapshot: &XlsxSnapshot) -> protocol::MutationOutcome<XlsxDiff> {
        plan_outcome(self.plan(snapshot, false))
    }

    fn inverse(&self, snapshot: &XlsxSnapshot) -> Result<Vec<XlsxMutation>, semio_framework_value::ValueError> {
        Ok(plan_inverse(self.plan(snapshot, true)))
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
