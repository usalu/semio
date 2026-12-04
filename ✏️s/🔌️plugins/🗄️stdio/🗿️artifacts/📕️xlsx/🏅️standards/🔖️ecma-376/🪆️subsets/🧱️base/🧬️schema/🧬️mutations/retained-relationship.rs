//! 🔗 Canonical relationship fields and inverse payloads for retained Store preparation.

use super::{remove_relationship::RemoveRelationship, set_relationship::SetRelationship, XlsxMutation, XlsxSnapshot};
use semio_s_artifact_stdio_xlsx_base_retained_relationship::{
    relationship_frame::RelationshipInverseMutation,
    relationship_source::{RelationshipFields, RelationshipMutationSource, RelationshipWriteFields},
};

impl RelationshipMutationSource for XlsxMutation {
    fn relationship_fields(&self) -> Option<RelationshipFields<'_>> {
        match self {
            Self::SetRelationship(operation) => Some(RelationshipFields {
                owner: &operation.owner,
                id: &operation.id,
                write: Some(RelationshipWriteFields {
                    rel_type: &operation.rel_type,
                    target: &operation.target,
                    external: operation.external,
                    index: operation.index,
                }),
            }),
            Self::RemoveRelationship(operation) => Some(RelationshipFields {
                owner: &operation.owner,
                id: &operation.id,
                write: None,
            }),
            _ => None,
        }
    }
}

impl RelationshipInverseMutation for XlsxMutation {
    fn inverse_remove(owner: String, id: String) -> Self {
        Self::RemoveRelationship(RemoveRelationship { owner, id })
    }

    fn inverse_set(owner: String, id: String, rel_type: String, target: String, external: bool, index: usize) -> Self {
        Self::SetRelationship(SetRelationship { owner, id, rel_type, target, external, index: Some(index) })
    }
}

use semio_framework_replication_retained::retained::RetainedMutation;
use semio_framework_value::{ValueError, ValueRefusalKind};
use semio_s_artifact_stdio_xlsx_base_retained_calculation::ResidentCalculation;
use semio_s_artifact_stdio_xlsx_base_retained_relationship::relationship_preparation::RetainedRelationship;
use semio_s_artifact_stdio_xlsx_base_retained_store::{
    RetainedContentType, RetainedNumericInsert, RetainedNumericRemove, RetainedReplacement,
    RoutedXlsxPreparation, XlsxMutationDispatch, XlsxPreparationRoute,
};
fn retained_package_route(mutation: &XlsxMutation) -> Option<XlsxPreparationRoute> {
    match mutation {
        XlsxMutation::SetContentType(_) | XlsxMutation::RemoveContentType(_) => Some(XlsxPreparationRoute::ContentType),
        XlsxMutation::SetRelationship(_) | XlsxMutation::RemoveRelationship(_) => Some(XlsxPreparationRoute::Relationship),
        XlsxMutation::SetCalculationProperties(_) => Some(XlsxPreparationRoute::Calculation),
        _ => None,
    }
}

impl XlsxMutation {
    /// 🧭 Reports whether the registry uses paid package preparation for the authored operation.
    pub fn uses_retained_package_preparation(&self) -> bool { retained_package_route(self).is_some() }
}

impl XlsxMutationDispatch for XlsxMutation {
    type Insertion = RetainedNumericInsert<Self>;
    type Replacement = RetainedReplacement<Self>;
    type Removal = RetainedNumericRemove<Self>;
    type ContentType = RetainedContentType<Self>;
    type Relationship = RetainedRelationship<Self>;
    type Calculation = ResidentCalculation<Self>;

    fn retained_route(&self) -> Result<XlsxPreparationRoute, ValueError> {
        retained_package_route(self).ok_or_else(|| ValueError::literal(ValueRefusalKind::UnsupportedOwner, "XLSX operation has no retained package preparation"))
    }
}

impl RetainedMutation<XlsxSnapshot> for XlsxMutation {
    type Preparation = RoutedXlsxPreparation<Self>;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn package_operations_select_explicit_retained_owners() {
        let set = XlsxMutation::inverse_set(String::new(), "rId1".into(), "urn:fixture".into(), "target".into(), true, 0);
        let remove = XlsxMutation::inverse_remove(String::new(), "rId1".into());
        let content = XlsxMutation::SetContentType(super::super::set_content_type::SetContentType {
            is_override: false, name: "fixture".into(), content_type: "application/test".into(), index: None,
        });
        let worksheet = XlsxMutation::MoveSheet(super::super::move_sheet::MoveSheet { name: "Sheet1".into(), index: 0 });
        assert!(matches!(set.retained_route(), Ok(XlsxPreparationRoute::Relationship)));
        assert!(matches!(remove.retained_route(), Ok(XlsxPreparationRoute::Relationship)));
        assert!(matches!(content.retained_route(), Ok(XlsxPreparationRoute::ContentType)));
        assert!(retained_package_route(&worksheet).is_none());
    }

    #[test]
    fn calculation_dispatch_keeps_the_preparation_off_the_inline_route() {
        use semio_s_artifact_stdio_xlsx_base_retained_calculation::RetainedCalculation;
        assert!(std::mem::size_of::<ResidentCalculation<XlsxMutation>>() < std::mem::size_of::<RetainedCalculation<XlsxMutation>>());
    }

    #[test]
    fn retained_relationship_inverse_preserves_owned_payloads() {
        let owner = String::new();
        let id = String::from("rId17");
        let rel_type = String::from("urn:example:relationship");
        let target = String::from("https://example.invalid/ä");
        let allocation = (id.as_ptr(), rel_type.as_ptr(), target.as_ptr());
        let mutation = XlsxMutation::inverse_set(owner, id, rel_type, target, true, 0);
        let fields = mutation.relationship_fields().expect("relationship fields");
        let write = fields.write.expect("set fields");
        assert_eq!((fields.owner.as_str(), fields.id.as_str()), ("", "rId17"));
        assert_eq!((write.rel_type.as_str(), write.target.as_str()), ("urn:example:relationship", "https://example.invalid/ä"));
        assert_eq!((write.external, write.index), (true, Some(0)));
        assert_eq!((fields.id.as_ptr(), write.rel_type.as_ptr(), write.target.as_ptr()), allocation);

        let owner = String::from("xl/workbook.xml");
        let id = String::from("rId9");
        let allocation = (owner.as_ptr(), id.as_ptr());
        let mutation = XlsxMutation::inverse_remove(owner, id);
        let fields = mutation.relationship_fields().expect("relationship fields");
        assert_eq!((fields.owner.as_str(), fields.id.as_str()), ("xl/workbook.xml", "rId9"));
        assert_eq!((fields.owner.as_ptr(), fields.id.as_ptr()), allocation);
        assert!(fields.write.is_none());
    }
}
