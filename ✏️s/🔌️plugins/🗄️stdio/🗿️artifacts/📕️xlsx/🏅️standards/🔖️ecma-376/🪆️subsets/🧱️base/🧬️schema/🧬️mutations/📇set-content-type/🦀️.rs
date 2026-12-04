//! 📇 `set-content-type` — writes one `[Content_Types].xml` entry: the extension default (`isOverride` false) or the part-name override (`isOverride` true) `name` takes
//! `contentType`; a new entry is inserted at `index` (last by default) and an existing one changed in place. It builds its own sparse diff from its payload and reads
//! of `base`; the inverse restores the previous content type at its position, or removes the entry it created.

use super::*;

//#region 🔖️Payload
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase")]
pub struct SetContentType {
    #[value(default)]
    pub is_override: bool,
    pub name: String,
    pub content_type: String,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub index: Option<usize>,
}

impl semio_s_artifact_stdio_xlsx_base_retained_store::ContentTypeMutationSource for XlsxMutation {
    fn content_type_fields(&self) -> Option<semio_s_artifact_stdio_xlsx_base_retained_store::ContentTypeFields<'_>> {
        use semio_s_artifact_stdio_xlsx_base_retained_store::ContentTypeFields;
        match self {
            Self::SetContentType(value) => Some(ContentTypeFields { is_override: value.is_override, name: &value.name, value: Some(&value.content_type), index: value.index }),
            Self::RemoveContentType(value) => Some(ContentTypeFields { is_override: value.is_override, name: &value.name, value: None, index: None }),
            _ => None,
        }
    }
}

impl semio_s_artifact_stdio_xlsx_base_retained_store::ContentTypeInverseMutation for XlsxMutation {
    fn inverse_remove(is_override: bool, name: String) -> Self {
        Self::RemoveContentType(remove_content_type::RemoveContentType { is_override, name })
    }
    fn inverse_set(is_override: bool, name: String, content_type: String, index: usize) -> Self {
        Self::SetContentType(SetContentType { is_override, name, content_type, index: Some(index) })
    }
}

impl protocol::MutationKind<XlsxSnapshot, XlsxMutation> for SetContentType {
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "set", entity: "content-type", kind: "set-content-type", record: "SetContentType" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native("Set content type", "Inhaltstyp setzen")
    }
    fn target(&self) -> Vec<String> {
        vec!["opc".to_string(), "contentTypes".to_string(), if self.is_override { "overrides" } else { "defaults" }.to_string(), self.name.clone()]
    }
}

impl protocol::ColdMutationKind<XlsxSnapshot, XlsxMutation> for SetContentType {
    fn diff(&self, base: &XlsxSnapshot) -> protocol::MutationOutcome<XlsxDiff> {
        opc_layer::outcome(opc_layer::with_package(base, |opc| opc_layer::content_type_write_diff(opc, self.is_override, &self.name, &self.content_type, self.index)))
    }
    fn inverse(&self, base: &XlsxSnapshot) -> Result<Vec<XlsxMutation>, semio_framework_value::ValueError> {
        let previous = opc_layer::with_package(base, |opc| opc_layer::content_type_at(opc, self.is_override, &self.name)).map_err(|message| semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, message))?;
        Ok(match previous {
            Some((at, content_type)) => vec![XlsxMutation::SetContentType(Self { is_override: self.is_override, name: self.name.clone(), content_type, index: Some(at) })],
            None => vec![XlsxMutation::RemoveContentType(remove_content_type::RemoveContentType { is_override: self.is_override, name: self.name.clone() })],
        })
    }
}
//#endregion 🔖️Payload
