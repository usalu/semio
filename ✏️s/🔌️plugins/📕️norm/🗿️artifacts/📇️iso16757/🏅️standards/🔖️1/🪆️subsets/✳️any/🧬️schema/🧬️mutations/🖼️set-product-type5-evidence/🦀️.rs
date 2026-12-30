//! 🖼️ Sparse product and variant Type 5 evidence mutation.

pub mod mutation {
    use semio_s_artifact_norm_iso16757_model::{Iso16757Snapshot, part_1::{Type5Evidence, valid_type5_assessed_at}};
    use semio_s_artifact_norm_iso16757_diff::{Iso16757Diff, Iso16757ProductsPatch, Iso16757ProductsRows, Iso16757Type5Update, Iso16757VariantType5Update};

    /// 🖼️ Replaces or clears evidence at one product or one of its variants.
    #[derive(Clone, Debug, PartialEq, dsl::MutationLeaf, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
    #[canonical_json(owner = semio_framework_pack_json)]
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[mutation_leaf(contract = ::protocol)]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    #[value(rename_all = "camelCase")]
    pub struct SetProductType5Evidence {
        pub product_id: String,
        pub variant_id: Option<String>,
        pub new_evidence: Option<Type5Evidence>,
    }

    impl<Op> protocol::MutationKind<Iso16757Snapshot, Op> for SetProductType5Evidence where Op: protocol::Mutation<Iso16757Snapshot, Diff = Iso16757Diff> + From<Self> {
        const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "set", entity: "product-type5-evidence", kind: "set-product-type5-evidence", record: "SetProductType5Evidence" };
        fn label(&self) -> semio_ui_locale::LocalizedLabel { semio_ui_locale::LocalizedLabel::native("Set Type 5 evidence", "Typ-5-Nachweis setzen") }
        fn target(&self) -> Vec<String> { std::iter::once(self.product_id.clone()).chain(self.variant_id.iter().cloned()).collect() }
    }

    impl<Op> protocol::ColdMutationKind<Iso16757Snapshot, Op> for SetProductType5Evidence where Op: protocol::ColdMutation<Iso16757Snapshot, ReferenceDiff = Iso16757Diff> + From<Self> {
        fn diff(&self, base: &Iso16757Snapshot) -> protocol::MutationOutcome<Iso16757Diff> {
            let Some(product) = base.catalogue.products.iter().find(|p| p.id == self.product_id) else { return protocol::MutationOutcome::error("mutation.target-missing", "Product does not exist.", [self.product_id.clone()]); };
            let old = match &self.variant_id { Some(id) => match product.variants.iter().find(|v| v.id == *id) { Some(v) => &v.type5, None => return protocol::MutationOutcome::error("mutation.target-missing", "Variant does not belong to product.", [id.clone()]) }, None => &product.type5 };
            if let Some(evidence) = &self.new_evidence {
                if !base.geometry.objects.contains_key(&evidence.geometry_id) { return protocol::MutationOutcome::error("mutation.target-missing", "Geometry does not exist.", [evidence.geometry_id.clone()]); }
                if let Some(assessment) = &evidence.recognition {
                    if !base.catalogue.product_classes.iter().any(|c| c.id == assessment.assessed_class_id) { return protocol::MutationOutcome::error("mutation.target-missing", "Product class does not exist.", [assessment.assessed_class_id.clone()]); }
                    if assessment.assessed_geometry_fingerprint.trim().is_empty() || assessment.assessor.trim().is_empty() || !valid_type5_assessed_at(&assessment.assessed_at) {
                        return protocol::MutationOutcome::fatal("mutation.invariant", "Recognition provenance must be valid.", [self.product_id.clone()]);
                    }
                }
            }
            if old == &self.new_evidence { return protocol::MutationOutcome::empty().warning("mutation.no-op", "Type 5 evidence is unchanged."); }
            let update = Iso16757Type5Update { value: self.new_evidence.clone() };
            let mut patch = Iso16757ProductsPatch::default();
            match &self.variant_id { Some(id) => patch.variant_type5.push(Iso16757VariantType5Update { id: id.clone(), evidence: update }), None => patch.type5 = Some(update) }
            protocol::MutationOutcome::new(Iso16757Diff { products: Some(Iso16757ProductsRows::modification(&self.product_id, patch)), ..Default::default() })
        }
        fn inverse(&self, base: &Iso16757Snapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
            let Some(product) = base.catalogue.products.iter().find(|p| p.id == self.product_id) else { return Ok(Vec::new()); };
            let old = match &self.variant_id { Some(id) => match product.variants.iter().find(|v| v.id == *id) { Some(v) => &v.type5, None => return Ok(Vec::new()) }, None => &product.type5 };
            Ok(vec![Op::from(Self { product_id: self.product_id.clone(), variant_id: self.variant_id.clone(), new_evidence: old.clone() })])
        }
    }
}
