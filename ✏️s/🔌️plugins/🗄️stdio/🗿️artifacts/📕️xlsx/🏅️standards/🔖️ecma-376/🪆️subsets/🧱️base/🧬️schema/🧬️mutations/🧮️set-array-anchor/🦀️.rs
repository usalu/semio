//! 🧮 Reversible insertion or removal of one authored array anchor.
use super::*;
pub use canonical_edit::dynamic_array_metadata::DynamicMetadataReceipt;

#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase")]
pub struct SetArrayAnchor {
    pub worksheet: cell_address::XlsxWorksheetAddress,
    pub first_row: u32,
    pub first_col: u32,
    pub last_row: u32,
    pub last_col: u32,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub row_index: Option<usize>,
    pub child_index: usize,
    pub result_revision: String,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub formula: Option<String>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub metadata_cell: Option<usize>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub metadata_edit: Option<DynamicMetadataReceipt>,
}

impl semio_s_artifact_stdio_xlsx_base_retained_store::ArrayAnchorMutationSource for XlsxMutation {
    fn array_anchor_fields(&self) -> Option<semio_s_artifact_stdio_xlsx_base_retained_store::ArrayAnchorFields<'_>> {
        let Self::SetArrayAnchor(value) = self else { return None; };
        if value.metadata_cell.is_some() || value.metadata_edit.is_some() { return None; }
        Some(semio_s_artifact_stdio_xlsx_base_retained_store::ArrayAnchorFields {
            worksheet: &value.worksheet, first_row: value.first_row, first_col: value.first_col,
            last_row: value.last_row, last_col: value.last_col, row_index: value.row_index,
            child_index: value.child_index, result_revision: &value.result_revision, formula: &value.formula,
        })
    }
}

pub mod inverse_transfer {
    //! ↩️ Paid ownership transfer for a previously validated array-anchor inverse.
    use super::{SetArrayAnchor,XlsxMutation,cell_address::XlsxWorksheetAddress};
    use semio_framework_value::{RetainedAllocationEffect,RetainedCloneProgress,RetainedWorkOutcome,RetirementDemand,ValueError,retained_clone::{OriginalSourceTurnIssuerIdentity,retained_clone_grant_admits}};
    use std::mem::size_of;

    /// 📦 Owns the exact prepared forward leaf and its separately prepared post address.
    pub struct ArrayAnchorInverseOwners{issuer:OriginalSourceTurnIssuerIdentity,forward:Option<SetArrayAnchor>,post:Option<XlsxWorksheetAddress>}
    impl Drop for ArrayAnchorInverseOwners{
        fn drop(&mut self){assert!(std::thread::panicking()||self.forward.is_none()&&self.post.is_none(),"array anchor inverse owners require paid handback");}
    }
    impl ArrayAnchorInverseOwners{
        /// 🔎 Borrows both resident inputs without moving either payload.
        pub fn inputs(&self)->Option<(&SetArrayAnchor,&XlsxWorksheetAddress)>{Some((self.forward.as_ref()?,self.post.as_ref()?))}
        /// 📏 Quotes movement of both original inputs into their resident owner.
        pub fn receive_demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Option<Self>>()+size_of::<Option<SetArrayAnchor>>()+size_of::<Option<XlsxWorksheetAddress>>(),depth:1,..Default::default()}}
        /// 📥 Captures previously validated owned inputs without duplicating any payload.
        pub fn receive(forward:&mut Option<SetArrayAnchor>,post:&mut Option<XlsxWorksheetAddress>,output:&mut Option<Self>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{
            let before=effect.performed_work();let result=(||{
                if output.is_some()||forward.as_ref().is_none_or(|value|value.formula.is_none()||value.metadata_cell.is_some()||value.metadata_edit.is_some())||post.is_none(){return Err(ValueError::invariant("array inverse requires a prepared creation and post address"));}
                let issuer=effect.work_source_turn().ok_or_else(||ValueError::invariant("array inverse needs original Source"))?.issuer();
                let demand=Self::receive_demand();if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?==0{return Ok(None);}
                if !effect.performed(1)?{return Ok(None);}
                *output=Some(Self{issuer,forward:forward.take(),post:post.take()});
                Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
            })();RetainedWorkOutcome{result,work:effect.performed_work()-before}
        }
        /// 📏 Quotes movement of the typed inverse and the retained original residual.
        pub fn finish_demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Option<Self>>()+size_of::<Option<SetArrayAnchor>>()+size_of::<Option<XlsxWorksheetAddress>>()+size_of::<SetArrayAnchor>()+size_of::<XlsxWorksheetAddress>()+size_of::<Option<XlsxMutation>>()+size_of::<String>(),depth:1,..Default::default()}}
        /// 📤 Moves an inverse after the caller validates the original target and exact post revision.
        pub fn finish(owner:&mut Option<Self>,residual:&mut Option<SetArrayAnchor>,inverse:&mut Option<XlsxMutation>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{
            let before=effect.performed_work();let result=(||{
                let Some(current)=owner.as_ref() else{return Ok(None);};
                if residual.is_some()||inverse.is_some()||current.forward.is_none()||current.post.is_none(){return Err(ValueError::invariant("array inverse outputs are not vacant"));}
                let issuer=effect.work_source_turn().ok_or_else(||ValueError::invariant("array inverse needs original Source"))?.issuer();
                let demand=Self::finish_demand();if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<2{return Ok(None);}
                if !effect.performed(1)?{return Ok(None);}if issuer!=current.issuer{return Err(ValueError::invariant("array inverse source changed"));}
                if !effect.performed(1)?{return Ok(None);}
                let mut owned=owner.take().expect("checked array inverse owner");let mut original=owned.forward.take().expect("checked original leaf");let worksheet=owned.post.take().expect("checked post address");
                let result_revision=std::mem::take(&mut original.worksheet.revision);
                *inverse=Some(XlsxMutation::SetArrayAnchor(SetArrayAnchor{worksheet,first_row:original.first_row,first_col:original.first_col,last_row:original.last_row,last_col:original.last_col,row_index:original.row_index,child_index:original.child_index,result_revision,formula:None,metadata_cell:None,metadata_edit:None}));
                *residual=Some(original);
                Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
            })();RetainedWorkOutcome{result,work:effect.performed_work()-before}
        }
        /// 📏 Quotes returning both unchanged inputs on cancellation.
        pub fn cancel_demand()->RetirementDemand{Self::receive_demand()}
        /// ♻️ Returns both original inputs without dropping their retained payloads.
        pub fn cancel(owner:&mut Option<Self>,forward:&mut Option<SetArrayAnchor>,post:&mut Option<XlsxWorksheetAddress>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{
            let before=effect.performed_work();let result=(||{
                let Some(current)=owner.as_ref() else{return Ok(None);};if forward.is_some()||post.is_some(){return Err(ValueError::invariant("array inverse handback slots occupied"));}
                let issuer=effect.work_source_turn().ok_or_else(||ValueError::invariant("array inverse needs original Source"))?.issuer();let demand=Self::cancel_demand();
                if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<2{return Ok(None);}
                if !effect.performed(1)?{return Ok(None);}if issuer!=current.issuer{return Err(ValueError::invariant("array inverse source changed"));}
                if !effect.performed(1)?{return Ok(None);}let mut owned=owner.take().expect("checked array inverse owner");*forward=owned.forward.take();*post=owned.post.take();
                Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
            })();RetainedWorkOutcome{result,work:effect.performed_work()-before}
        }
    }
}


impl protocol::MutationKind<XlsxSnapshot, XlsxMutation> for SetArrayAnchor {
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "set", entity: "array-anchor", kind: "set-array-anchor", record: "SetArrayAnchor" };
    fn label(&self) -> semio_ui_locale::LocalizedLabel { semio_ui_locale::LocalizedLabel::native("Set array anchor", "Matrixanker setzen") }
    fn target(&self) -> Vec<String> { vec!["xmlParts".into(), self.worksheet.part_path.clone(), "document".into(), "root".into()] }
}

impl protocol::ColdMutationKind<XlsxSnapshot, XlsxMutation> for SetArrayAnchor {
    fn diff(&self, base: &XlsxSnapshot) -> protocol::MutationOutcome<XlsxDiff> {
        plan_outcome(canonical_edit::set_array_anchor_plan(base, self, false))
    }

    fn inverse(&self, base: &XlsxSnapshot) -> Result<Vec<XlsxMutation>, semio_framework_value::ValueError> {
        Ok(plan_inverse(canonical_edit::set_array_anchor_plan(base, self, true)))
    }
}
