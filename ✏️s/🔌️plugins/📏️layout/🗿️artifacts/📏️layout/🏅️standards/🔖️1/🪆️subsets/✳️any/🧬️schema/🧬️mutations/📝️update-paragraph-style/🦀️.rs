//! 📝️ `update-paragraph-style` — replaces one paragraph style's typography.

#[cfg(test)] use semio_s_artifact_layout_layout_mutations::LayoutMutation;
use semio_s_artifact_layout_layout_diff::{LayoutParagraphStylesDelta, ParagraphStylePatch};
use semio_s_artifact_layout_layout_diff::LayoutParagraphStylesModification;
use semio_s_artifact_layout_layout_diff::LayoutDiff;
use semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot;
use protocol::{MutationKind, SemanticDescriptor};
use semio_framework_value_derive::{FromValue, ToValue};

#[derive(Clone, Debug, Default, dsl::MutationLeaf, ToValue, FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "testkit"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "testkit"), serde(rename_all = "camelCase"))]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase")]
pub struct UpdateParagraphStyle {
    pub id: String,
    pub name: String,
    pub font_family: String,
    pub font_size: f64,
    pub font_weight: u32,
    pub leading: f64,
    pub tracking: f64,
    pub alignment: String,
    #[cfg_attr(any(test, feature = "testkit"), serde(default, skip_serializing_if = "Option::is_none"))]
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub space_before: Option<f64>,
    #[cfg_attr(any(test, feature = "testkit"), serde(default, skip_serializing_if = "Option::is_none"))]
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub space_after: Option<f64>,
    #[cfg_attr(any(test, feature = "testkit"), serde(default, skip_serializing_if = "Option::is_none"))]
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub first_line_indent: Option<f64>,
    #[cfg_attr(any(test, feature = "testkit"), serde(default, skip_serializing_if = "Option::is_none"))]
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub left_indent: Option<f64>,
    #[cfg_attr(any(test, feature = "testkit"), serde(default, skip_serializing_if = "Option::is_none"))]
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub right_indent: Option<f64>,
    #[cfg_attr(any(test, feature = "testkit"), serde(default, skip_serializing_if = "Option::is_none"))]
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub list_kind: Option<String>,
    #[cfg_attr(any(test, feature = "testkit"), serde(default, skip_serializing_if = "Option::is_none"))]
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub list_marker: Option<String>,
}

impl<Op> MutationKind<LayoutSnapshot, Op> for UpdateParagraphStyle where Op: protocol::Mutation<LayoutSnapshot, Diff = semio_s_artifact_layout_layout_diff::LayoutDiff> + From<crate::update_paragraph_style::UpdateParagraphStyle> {
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "update", entity: "paragraph-style", kind: "update-paragraph-style", record: "UpdatedParagraphStyle" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native(&format!("Update paragraph style \"{}\"", self.name), &format!("Absatzformat \"{}\" aktualisieren", self.name))
    }
    fn target(&self) -> Vec<String> {
        vec![self.id.clone()]
    }
}

impl<Op> protocol::ColdMutationKind<LayoutSnapshot, Op> for UpdateParagraphStyle where Op: protocol::ColdMutation<LayoutSnapshot, ReferenceDiff = semio_s_artifact_layout_layout_diff::LayoutDiff> + From<crate::update_paragraph_style::UpdateParagraphStyle> {
    fn diff(&self, base: &LayoutSnapshot) -> protocol::MutationOutcome<LayoutDiff> {
        diff_update_paragraph_style(self, base)
    }
    fn inverse(&self, base: &LayoutSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
    Ok({
        inverse_update_paragraph_style(self, base)?
    
    })
}
}

fn alignment_ok(value: &str) -> bool {
    matches!(value, "left" | "center" | "right" | "justify")
}

pub fn diff_update_paragraph_style(payload: &UpdateParagraphStyle, base: &LayoutSnapshot) -> protocol::MutationOutcome<LayoutDiff> {
    let Some(style) = base.paragraph_styles.iter().find(|style| style.id == payload.id) else {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("Paragraph style \"{}\" does not exist.", payload.id), [payload.id.clone()]);
    };
    if !payload.font_size.is_finite() || payload.font_size <= 0.0 || !payload.leading.is_finite() || payload.leading <= 0.0 || !payload.tracking.is_finite() || payload.font_weight == 0 || !alignment_ok(&payload.alignment) || payload.name.trim().is_empty() || payload.font_family.trim().is_empty() {
        return protocol::MutationOutcome::fatal("mutation.invariant", "A paragraph style needs a name, a font family, a positive size and leading, a finite tracking, a non-zero weight, and alignment left, center, right, or justify.", std::iter::empty::<String>());
    }
    if !semio_s_artifact_layout_layout_model::validation::paragraph_layout_valid(payload.space_before, payload.space_after, payload.first_line_indent, payload.left_indent, payload.right_indent, payload.list_kind.as_deref(), payload.list_marker.as_deref()) {
        return protocol::MutationOutcome::fatal("mutation.invariant", semio_s_artifact_layout_layout_model::validation::PARAGRAPH_LAYOUT_RULE, std::iter::empty::<String>());
    }
    if style.name == payload.name && style.font_family == payload.font_family && semio_framework_value::equal_f64(style.font_size, payload.font_size) && style.font_weight == payload.font_weight && semio_framework_value::equal_f64(style.leading, payload.leading) && semio_framework_value::equal_f64(style.tracking, payload.tracking) && style.alignment == payload.alignment && semio_s_artifact_layout_layout_model::equality::equal_optional_f64(style.space_before, payload.space_before) && semio_s_artifact_layout_layout_model::equality::equal_optional_f64(style.space_after, payload.space_after) && semio_s_artifact_layout_layout_model::equality::equal_optional_f64(style.first_line_indent, payload.first_line_indent) && semio_s_artifact_layout_layout_model::equality::equal_optional_f64(style.left_indent, payload.left_indent) && semio_s_artifact_layout_layout_model::equality::equal_optional_f64(style.right_indent, payload.right_indent) && style.list_kind == payload.list_kind && style.list_marker == payload.list_marker {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", "Paragraph style is already set to that value.");
    }
    protocol::MutationOutcome::new(LayoutDiff {
        paragraph_styles: Some(LayoutParagraphStylesDelta {
            modified: vec![LayoutParagraphStylesModification {
                id: payload.id.clone(),
                patch: ParagraphStylePatch {
                    name: Some(payload.name.clone()),
                    font_family: Some(payload.font_family.clone()),
                    font_size: Some(payload.font_size),
                    font_weight: Some(payload.font_weight),
                    leading: Some(payload.leading),
                    tracking: Some(payload.tracking),
                    alignment: Some(payload.alignment.clone()),
                    space_before: (style.space_before.is_some() || payload.space_before.is_some()).then_some(payload.space_before),
                    space_after: (style.space_after.is_some() || payload.space_after.is_some()).then_some(payload.space_after),
                    first_line_indent: (style.first_line_indent.is_some() || payload.first_line_indent.is_some()).then_some(payload.first_line_indent),
                    left_indent: (style.left_indent.is_some() || payload.left_indent.is_some()).then_some(payload.left_indent),
                    right_indent: (style.right_indent.is_some() || payload.right_indent.is_some()).then_some(payload.right_indent),
                    list_kind: (style.list_kind.is_some() || payload.list_kind.is_some()).then_some(payload.list_kind.clone()),
                    list_marker: (style.list_marker.is_some() || payload.list_marker.is_some()).then_some(payload.list_marker.clone()),
                },
            }],
            ..Default::default()
        }),
        ..Default::default()
    })
}

pub fn inverse_update_paragraph_style<Op: From<crate::update_paragraph_style::UpdateParagraphStyle>>(payload: &UpdateParagraphStyle, base: &LayoutSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
    Ok((|| {
    let Some(style) = base.paragraph_styles.iter().find(|style| style.id == payload.id) else { return Vec::new() };
    vec![Op::from(UpdateParagraphStyle {
        id: style.id.clone(),
        name: style.name.clone(),
        font_family: style.font_family.clone(),
        font_size: style.font_size,
        font_weight: style.font_weight,
        leading: style.leading,
        tracking: style.tracking,
        alignment: style.alignment.clone(),
        space_before: style.space_before,
        space_after: style.space_after,
        first_line_indent: style.first_line_indent,
        left_indent: style.left_indent,
        right_indent: style.right_indent,
        list_kind: style.list_kind.clone(),
        list_marker: style.list_marker.clone(),
    })]

    })())
}


impl PartialEq for UpdateParagraphStyle {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
            && self.name == other.name
            && self.font_family == other.font_family
            && semio_framework_value::equal_f64(self.font_size, other.font_size)
            && self.font_weight == other.font_weight
            && semio_framework_value::equal_f64(self.leading, other.leading)
            && semio_framework_value::equal_f64(self.tracking, other.tracking)
            && self.alignment == other.alignment
            && semio_s_artifact_layout_layout_model::equality::equal_optional_f64(self.space_before, other.space_before)
            && semio_s_artifact_layout_layout_model::equality::equal_optional_f64(self.space_after, other.space_after)
            && semio_s_artifact_layout_layout_model::equality::equal_optional_f64(self.first_line_indent, other.first_line_indent)
            && semio_s_artifact_layout_layout_model::equality::equal_optional_f64(self.left_indent, other.left_indent)
            && semio_s_artifact_layout_layout_model::equality::equal_optional_f64(self.right_indent, other.right_indent)
            && self.list_kind == other.list_kind
            && self.list_marker == other.list_marker
    }
}
