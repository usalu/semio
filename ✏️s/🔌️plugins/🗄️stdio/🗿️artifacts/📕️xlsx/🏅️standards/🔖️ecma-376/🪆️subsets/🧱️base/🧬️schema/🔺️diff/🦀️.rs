//! 🔺️ Handcrafted sparse diff over the canonical XLSX authority: non-XML OPC state plus one
//! logical XML document per XML-bearing content part. Semantic workbook data is never diffed as
//! an independent persisted tree.
//!
//! **OPC diff**: the shared [`OpcDiff`] of `zip::opc::diff` (content-type entries, parts and relationship owners as positional list deltas); the XML parts are a
//! positional list delta of the kernel (`protocol::list_delta`) whose patch carries the part's content type and its document diff.

use crate::standards::v_ecma_376::subsets::base::schema::snapshot::{XlsxXmlPart};
use crate::standards::v_ecma_376::subsets::base::schema::vocabulary::{element_matches, expanded_element_name, namespace_scope, SML_NS, SML_NS_STRICT};
use crate::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSnapshot;
use framework_schema::ArtifactSchema;
use protocol::command::{ColdDiffAlgebra, DiffAlgebra};
use protocol::{MutationApplyError, MutationApplyResult, ColdMutationDiff, MutationDiff};
use semio_s_artifact_stdio_xml::schema::diff::XmlDiff;
use semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;
use semio_s_artifact_stdio_xml::{XmlSnapshot, STDIO_XML_DOCUMENT_SCHEMA};
use semio_s_artifact_stdio_zip::opc::{OpcContentTypes, OpcPackage, OpcPart, OpcRelationship, OpcTargetMode};
use semio_s_artifact_stdio_contract::kernel::list_delta::RowPatch;
use semio_s_artifact_stdio_contract::list_delta::compose_optional;
use semio_s_artifact_stdio_zip::opc::diff::{OpcContentTypeChange, OpcRelatedPartChange, OpcRelationshipChange};
use semio_s_artifact_stdio_zip_opc_retained::retained_content_type::OpcContentTypePreflightSource;
pub use semio_s_artifact_stdio_zip::opc::diff::OpcDiff;
use std::collections::BTreeMap;


pub mod retained_parts {
//! 🪢 Original snapshot projection for the sparse XML part frontier.
use super::{XlsxSnapshot,XlsxXmlPart};
use semio_framework_value::retained_clone::RetainedNativeFieldProjection;
use semio_s_artifact_stdio_xml::schema::snapshot::XmlDocument;
pub use semio_s_artifact_stdio_xml::schema::diff::{XmlDiff as RetainedXmlDiff,XmlNodeDiff as RetainedXmlNodeDiff,XmlChildrenDiff as RetainedXmlChildrenDiff,retained_added::RetainedXmlAddedNodeFrame};
pub use semio_s_artifact_stdio_xml::schema::diff::{retained_children_clone::{RetainedXmlCaptureContext,RetainedXmlCaptureProducer,RetainedXmlChildrenClone},retained_children_source::RetainedXmlChildrenSource,retained_clone_removal::RetainedXmlCloneRemoval,retained_splice::RetainedXmlChildRemoval};

fn xml_parts(snapshot:&XlsxSnapshot)->&Vec<XlsxXmlPart>{&snapshot.xml_parts}
fn document(part:&XlsxXmlPart)->&XmlDocument{&part.document}

/// 📎 Selects the actual XML part vector under its original retained snapshot lease.
pub fn xml_parts_projection()->RetainedNativeFieldProjection<XlsxSnapshot,Vec<XlsxXmlPart>>{
    unsafe { RetainedNativeFieldProjection::new(xml_parts,0) }
}

/// 📄 Selects the actual document field of an already retained XML part.
pub fn document_projection()->RetainedNativeFieldProjection<XlsxXmlPart,XmlDocument>{
    unsafe { RetainedNativeFieldProjection::new(document,0) }
}

/// 🧭 Original retained index over the actual XML part vector.
pub use semio_s_artifact_stdio_xlsx_base_worksheet_edit::retained_part_index::RetainedXmlPartIndex;

/// 🧭 Retained root preflight and original physical binding.
pub mod retained_root {
//! 🧭 Bounded root classification before selecting a retained worksheet diff.
use super::super::{XlsxDiff,XlsxSnapshot,retained_parts::RetainedXmlDiff,retained_source::SparseDiffSourceFrontier,worksheet_insertion::{WorksheetPartBinding,WorksheetPartLookup}};
use semio_framework_value_native_decoding_loan::NativeDecodeWithRetirement;
use semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;
use crate::standards::v_ecma_376::subsets::base::schema::vocabulary::revision::WorksheetChildInsertion;
use semio_s_artifact_stdio_xlsx_base_worksheet_edit::worksheet_root_name::WorksheetRootNameProof;
use semio_s_artifact_stdio_xlsx_base_worksheet_edit::worksheet_path_name::WorksheetPathNameProof;
use semio_s_artifact_stdio_xlsx_base_worksheet_edit::{commit_source_frontier::WorksheetCommitSourceFrontier,commit_sources::WorksheetCommitSources};
use semio_s_artifact_stdio_xlsx_base_worksheet_edit::{
    anchor_commit_sources::{WorksheetAnchorAdmissionLane,WorksheetAnchorAlias,WorksheetAnchorAliasMut,WorksheetAnchorCommitSources},
    anchor_drive::WorksheetAnchorDrive,
};
use semio_s_artifact_stdio_xml::schema::diff::XmlNodeDiff;
use semio_s_artifact_stdio_xlsx_base_worksheet_edit::{
    candidate_frontier::{WorksheetCandidateFrontier,WorksheetCapturePrefixStage},
    capture_metadata::{WorksheetMetadataCancelStage,WorksheetMetadataDrive,WorksheetMetadataDriveStage,WorksheetMetadataDriveStatus,WorksheetMetadataDriveStep,WorksheetMetadataPostStage,WorksheetMetadataRejectionDrive,WorksheetMetadataRejectionStage},
    capture_receiver::{WorksheetCaptureMetadata,WorksheetCaptureReceiveStage},
    sparse_diff_source::SparseDiffModification,
};
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneProgress,RetainedWorkOutcome,RetirementDemand,ValueError,retained_clone::{OriginalSourceTurnIssuerIdentity,RetainedCloneBinding,RetainedCloneRef,RetainedCursorRelease,RetainedOwnedProjectionAdmission,retained_clone_grant_admits}};
use semio_framework_value::{OriginalRetirementCloseLoan,OriginalRetirementPoll,RetainedCloneGrant,RetainedCloneStep,RetainedWorkPoll};
use semio_os_kernel::{self as protocol,RetainedDiffPreflightAdvance,RetainedDone,RetainedReply};
use std::mem::size_of;
use semio_s_artifact_stdio_xlsx_base_workbook_physical_commit::{WorkbookPhysicalBacking,WorkbookPhysicalCommit,workbook_physical_backing};
use semio_s_artifact_stdio_zip_opc_retained::{content_type_apply::ContentTypePlan, relationship_apply::RelationshipPlan};
use semio_s_artifact_stdio_zip_opc_owner_retained::{relationship_owner_apply::RelationshipOwnerPlan, relationship_owner_insertion::RelationshipOwnerInsertion};

/// 🧭 Distinguishes empty, one possible worksheet modification and all other authored shapes.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum RootShape{Empty,WorksheetCandidate,WorksheetAppendCandidate,WorkbookCandidate,ContentTypeEdit,RelationshipEdit,RelationshipOwnerInsertion,RelationshipOwnerRemoval,Other}
/// 🔎 Classifies sparse package and XML shapes before source-bound preflight.
pub fn root_shape(diff:&XlsxDiff)->RootShape{
    if let Some(opc)=diff.opc.as_ref(){
        use semio_s_artifact_stdio_zip::opc::diff::{OpcRelationshipEdit::{Insert, Modify, Move, Remove}, OpcRelationshipOwnerEdit::{Insert as InsertOwner, Remove as RemoveOwner}};
        return if diff.worksheet_insert_shape().is_some(){RootShape::WorksheetAppendCandidate}
        else if diff.xml_parts.is_some(){RootShape::Other}
        else if opc.single_content_type_edit().is_some(){RootShape::ContentTypeEdit}
        else if matches!(opc.single_relationship_edit(),Some((_,Insert(_)|Modify(_)|Move(_)|Remove(_)))){RootShape::RelationshipEdit}
        else if matches!(opc.single_relationship_owner_edit(),Some(InsertOwner(_))){RootShape::RelationshipOwnerInsertion}
        else if matches!(opc.single_relationship_owner_edit(),Some(RemoveOwner(_))){RootShape::RelationshipOwnerRemoval}
        else{RootShape::Other};
    }
    let Some(parts)=diff.xml_parts.as_ref() else{return RootShape::Empty};
    if !parts.removed.is_empty()||!parts.inserted.is_empty()||!parts.moved.is_empty(){return RootShape::Other}
    match parts.modified.as_slice(){
        []=>RootShape::Empty,
        [row] if row.patch.content_type.is_none()=>match row.patch.document.as_ref(){
            Some(document) if semio_s_artifact_stdio_xlsx_base_worksheet_edit::workbook_child_diff::single_workbook_child(document).is_some()=>RootShape::WorkbookCandidate,
            Some(_)=>RootShape::WorksheetCandidate,
            None=>RootShape::Other,
        },
        _=>RootShape::Other,
    }
}
struct RootWitness{source:(u64,usize,usize,usize),issuer:OriginalSourceTurnIssuerIdentity,shape:RootShape}
#[derive(Clone,Copy)]
enum SourceSelection { Classify, Source, StartLookup, Lookup, StartName, Name, StartPath, Path, AnchorAliases, CommitAliases, Complete }

/// 🚦 Routes the next ordered entry point by its native owning controller.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum WorksheetPreflightStage{
    SourceSelection,
    CapturePrefix,
    CaptureDrain,
    Receive(WorksheetCaptureReceiveStage),
    CaptureRejection,
    Indexed,
}

#[derive(Clone,Copy)]
enum SourceClose { CaptureMetadataFailure, CaptureMetadata, AnchorCandidate, Candidate, SealAnchor, AnchorAlias, AnchorMetadata, SealCommit, CommitAlias, CommitMetadata, WorksheetProof, Document, DiffWitness, RootWitness, Complete }

/// 📏 Describes the next funded source-close action and its native control requirements.
pub struct WorksheetSourceCloseQuote {
    pub demand: RetirementDemand,
    pub work: u64,
    pub original_birth: bool,
    pub original_control: bool,
}

impl WorksheetSourceCloseQuote {
    fn local(demand:RetirementDemand,work:u64)->Self{
        Self{demand,work,original_birth:false,original_control:false}
    }

    fn alias<T:Sync>(alias:&RetainedOwnedProjectionAdmission<T>,body:usize)->Result<Self,ValueError>{
        Ok(Self {
            demand:alias.close_demand(body)?, work:alias.close_work_demand(body)?,
            original_birth:alias.requires_original_birth(), original_control:alias.requires_original_control(),
        })
    }
}

fn close_changed()->ValueError{ValueError::invariant("XLSX original source closure changed")}

fn close_alias_into<'r,T:Sync>(alias:&mut RetainedOwnedProjectionAdmission<T>,original:Option<&mut OriginalRetirementCloseLoan<'_>>,body:usize,effect:&mut RetainedAllocationEffect<'_>,reply:RetainedReply<'r,RetainedCloneStep>,recover:bool)->Result<RetainedDone<'r,RetainedCloneStep>,ValueError>{
    match (alias.requires_original_control(),original,recover) {
        (true,Some(original),false)=>alias.close_original_into(original,body,effect,reply.progress()),
        (true,Some(original),true)=>alias.recover_close_original_into(original,body,effect,reply.progress()),
        (true,None,_)=>Err(close_changed()),
        (false,_,false)=>alias.close_into(body,effect,reply.progress()),
        (false,_,true)=>alias.recover_close_into(body,effect,reply.progress()),
    }
}

fn worksheet_content_type(snapshot:&XlsxSnapshot,binding:&WorksheetPartBinding)->Result<(),ValueError>{
    let part=binding.part_index().and_then(|index|snapshot.xml_parts.get(index))
        .ok_or_else(||ValueError::invariant("XLSX worksheet part absent"))?;
    if part.content_type!="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml" {
        return Err(ValueError::invariant("XLSX matched part is not a worksheet"));
    }
    Ok(())
}
struct WorkbookBacking(WorkbookPhysicalBacking);
impl Default for WorkbookBacking{fn default()->Self{Self(workbook_physical_backing())}}
impl WorkbookBacking {
    fn release_selected(&self)->bool{!self.0.terminal_is_empty()&&self.0.get().is_none_or(WorkbookPhysicalCommit::terminal_is_empty)}
    fn birth_into<'r>(&mut self,body:usize,maximum:u64,effect:&mut RetainedAllocationEffect<'_>,reply:RetainedReply<'r,RetainedDiffPreflightAdvance>)->Result<RetainedDone<'r,RetainedDiffPreflightAdvance>,ValueError>{
        if self.0.birth_work_demand()>maximum||self.0.birth_demand()?.copy_bytes>body{
            return Ok(reply.complete(Ok(RetainedDiffPreflightAdvance::Progress(Default::default()))));
        }
        let mut step=None;
        drop(self.0.birth_retirement_into(effect,RetainedReply::borrow(&mut step)?)?);
        Ok(reply.complete(step.ok_or_else(close_changed)?.map(|step|RetainedDiffPreflightAdvance::Progress(step.progress()))))
    }
    fn release_proof()->RetainedCursorRelease<WorkbookPhysicalCommit>{
        unsafe{RetainedCursorRelease::native(WorkbookPhysicalCommit::terminal_is_empty)}
    }
}

/// 🧳 Keeps root admission and the real original-source document frontier in one owner.
#[derive(Default)]
pub struct XlsxRootPreflight{root:Option<RootWitness>,workbook:WorkbookBacking,opc_edit:ContentTypePlan,relationships:RelationshipPlan,relationship_owner:RelationshipOwnerPlan,relationship_owner_insertion:RelationshipOwnerInsertion,source:SparseDiffSourceFrontier,lookup:Option<WorksheetPartLookup>,binding:Option<WorksheetPartBinding>,name:Option<WorksheetRootNameProof>,path:Option<WorksheetPathNameProof>,commit:WorksheetCommitSourceFrontier,candidate:WorksheetCandidateFrontier,capture_metadata:WorksheetMetadataDrive,capture_rejection:WorksheetMetadataRejectionDrive,anchor_sources:Option<WorksheetAnchorCommitSources>,anchor:WorksheetAnchorDrive}
impl XlsxRootPreflight{
    /// 📏 Quotes the fixed classification witness without reading the diff.
    pub fn classify_demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Option<RootWitness>>(),depth:1,..Default::default()}}
    /// ⛽ Quotes the root source check and constant-shape classification.
    pub fn classify_work()->u64{2}
    /// 🎟️ Classifies the exact original diff after paying its witness and bounded work.
    pub fn classify(&mut self,diff:RetainedCloneRef<'_,XlsxDiff>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<(RootShape,RetainedCloneProgress)>>{
        let before=effect.performed_work();let result=(||{
            if self.root.is_some()||!self.source.terminal_is_empty()||self.lookup.is_some()||self.binding.is_some()||self.name.is_some()||self.path.is_some(){return Err(ValueError::invariant("XLSX root preflight already selected"));}
            let issuer=effect.work_source_turn().ok_or_else(||ValueError::invariant("XLSX root preflight requires original Source"))?.issuer();let demand=Self::classify_demand();
            if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<Self::classify_work(){return Ok(None)}
            if !effect.performed(Self::classify_work())?{return Ok(None)}let shape=root_shape(diff.get());self.root=Some(RootWitness{source:diff.reference_identity(),issuer,shape});
            Ok(Some((shape,RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()})))
        })();RetainedWorkOutcome{result,work:effect.performed_work()-before}
    }
    fn candidate(&self,diff:RetainedCloneRef<'_,XlsxDiff>,effect:&RetainedAllocationEffect<'_>)->Result<(),ValueError>{
        let root=self.root.as_ref().ok_or_else(||ValueError::invariant("XLSX root preflight is not classified"))?;
        if root.shape!=RootShape::WorksheetCandidate||root.source!=diff.reference_identity()||effect.work_source_turn().ok_or_else(||ValueError::invariant("XLSX preflight requires original Source"))?.issuer()!=root.issuer{return Err(ValueError::invariant("XLSX worksheet candidate source changed"))}Ok(())
    }
    /// 📏 Quotes the actual retained witness or XML document alias for the selected candidate.
    pub fn source_demand(&self,diff:RetainedCloneRef<'_,XlsxDiff>)->Result<RetirementDemand,ValueError>{if !self.root.as_ref().is_some_and(|root|root.shape==RootShape::WorksheetCandidate&&root.source==diff.reference_identity()){return Err(ValueError::invariant("XLSX worksheet candidate is not selected"))}self.source.demand(diff)}
    /// ⛽ Quotes work for the selected original-source frontier.
    pub fn source_work(&self,diff:RetainedCloneRef<'_,XlsxDiff>)->Result<u64,ValueError>{self.source_demand(diff)?;self.source.work_demand(diff)}
    /// ⏭️ Drives the actual retained source frontier; later worksheet gates still prove the physical insertion.
    pub fn source_into<'r>(&mut self,diff:RetainedCloneRef<'_,XlsxDiff>,body:usize,maximum:u64,effect:&mut RetainedAllocationEffect<'_>,reply:RetainedReply<'r,RetainedDiffPreflightAdvance>,recover:bool)->Result<RetainedDone<'r,RetainedDiffPreflightAdvance>,ValueError>{self.candidate(diff,effect)?;self.source.preflight_into(diff,body,maximum,effect,reply,recover)}
    /// 📖 Borrows the admitted original XML patch after its reply has settled.
    pub fn document(&self)->Result<RetainedCloneRef<'_,RetainedXmlDiff>,ValueError>{if !self.source.flight.idle(){return Err(ValueError::invariant("XLSX document admission is pending"))}self.source.document.borrow()}
    /// 📏 Quotes the original physical-part lookup witness.
    pub fn lookup_birth_demand()->RetirementDemand{WorksheetPartLookup::birth_demand()}
    /// 🎟️ Starts lookup only after the actual source document has been admitted.
    pub fn begin_lookup(&mut self,snapshot:RetainedCloneRef<'_,XlsxSnapshot>,diff:RetainedCloneRef<'_,XlsxDiff>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{
        if let Err(error)=self.candidate(diff,effect).and_then(|_|self.document().map(|_|())){return RetainedWorkOutcome{result:Err(error),work:0}}if self.lookup.is_some()||self.binding.is_some(){return RetainedWorkOutcome{result:Err(ValueError::invariant("XLSX part lookup already selected")),work:0}}WorksheetPartLookup::receive(snapshot,diff,0,&mut self.lookup,effect)
    }
    /// 📏 Quotes the next bounded original-part comparison.
    pub fn lookup_demand(&self)->Result<RetirementDemand,ValueError>{if self.binding.is_some(){return Err(ValueError::invariant("XLSX part binding already matched"))}Ok(self.lookup.as_ref().ok_or_else(||ValueError::invariant("XLSX part lookup absent"))?.demand())}
    /// ⏭️ Exhausts the original part list and admits a binding only for a unique exact match.
    pub fn advance_lookup(&mut self,snapshot:RetainedCloneRef<'_,XlsxSnapshot>,diff:RetainedCloneRef<'_,XlsxDiff>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{
        if let Err(error)=self.candidate(diff,effect){return RetainedWorkOutcome{result:Err(error),work:0}}let Some(lookup)=self.lookup.as_mut() else{return RetainedWorkOutcome{result:Err(ValueError::invariant("XLSX part lookup absent")),work:0}};lookup.advance(snapshot,diff,&mut self.binding,effect)
    }
    /// 📏 Quotes the source-bound worksheet root-name proof.
    pub fn name_birth_demand()->RetirementDemand{WorksheetRootNameProof::birth_demand()}
    /// 🎟️ Starts the root-name proof only on the unique physical part binding.
    pub fn begin_name(&mut self,snapshot:RetainedCloneRef<'_,XlsxSnapshot>,diff:RetainedCloneRef<'_,XlsxDiff>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{if let Err(error)=self.candidate(diff,effect){return RetainedWorkOutcome{result:Err(error),work:0}}let Some(binding)=self.binding.as_ref() else{return RetainedWorkOutcome{result:Err(ValueError::invariant("XLSX part binding absent")),work:0}};WorksheetRootNameProof::receive(binding,snapshot,diff,&mut self.name,effect)}
    /// 📏 Quotes one root qualified-name or namespace scan turn.
    pub fn name_demand(&self)->Result<RetirementDemand,ValueError>{Ok(self.name.as_ref().ok_or_else(||ValueError::invariant("XLSX root-name proof absent"))?.demand())}
    /// ⏭️ Advances the source-bound root-name and namespace proof.
    pub fn advance_name(&mut self,snapshot:RetainedCloneRef<'_,XlsxSnapshot>,diff:RetainedCloneRef<'_,XlsxDiff>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{if let Err(error)=self.candidate(diff,effect){return RetainedWorkOutcome{result:Err(error),work:0}}let Some(binding)=self.binding.as_ref() else{return RetainedWorkOutcome{result:Err(ValueError::invariant("XLSX part binding absent")),work:0}};let Some(name)=self.name.as_mut() else{return RetainedWorkOutcome{result:Err(ValueError::invariant("XLSX root-name proof absent")),work:0}};name.advance(binding,snapshot,diff,effect)}
    /// ✅ Reports only that this matched part has a SpreadsheetML worksheet root.
    pub fn name_is_proved(&self)->bool{self.name.as_ref().is_some_and(WorksheetRootNameProof::is_proved)}
    /// 📏 Quotes the complete original path and authored-node proof.
    pub fn path_birth_demand()->RetirementDemand{WorksheetPathNameProof::birth_demand::<XlsxSnapshot,XlsxDiff>()}
    /// ⛽ Quotes the binding projections and path-proof birth.
    pub fn path_birth_work()->Result<u64,ValueError>{WorksheetPathNameProof::birth_work::<XlsxSnapshot,XlsxDiff>()}
    /// 🎟️ Starts the path proof after the worksheet root namespace is proved.
    pub fn begin_path(&mut self,snapshot:RetainedCloneRef<'_,XlsxSnapshot>,diff:RetainedCloneRef<'_,XlsxDiff>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{if let Err(error)=self.candidate(diff,effect){return RetainedWorkOutcome{result:Err(error),work:0}}if !self.name_is_proved(){return RetainedWorkOutcome{result:Err(ValueError::invariant("XLSX worksheet root name is not proved")),work:0}}let Some(binding)=self.binding.as_ref() else{return RetainedWorkOutcome{result:Err(ValueError::invariant("XLSX part binding absent")),work:0}};WorksheetPathNameProof::receive(binding,snapshot,diff,&mut self.path,effect)}
    /// 📏 Quotes one fixed-ancestor path-name scan.
    pub fn path_demand(&self)->Result<RetirementDemand,ValueError>{Ok(self.path.as_ref().ok_or_else(||ValueError::invariant("XLSX path proof absent"))?.demand::<XlsxSnapshot,XlsxDiff>())}
    /// ⛽ Quotes one bounded original child projection and scan.
    pub fn path_work(&self)->Result<u64,ValueError>{self.path.as_ref().ok_or_else(||ValueError::invariant("XLSX path proof absent"))?.work::<XlsxSnapshot,XlsxDiff>()}
    /// ⏭️ Advances the original ancestor and edited-node name proof.
    pub fn advance_path(&mut self,snapshot:RetainedCloneRef<'_,XlsxSnapshot>,diff:RetainedCloneRef<'_,XlsxDiff>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{if let Err(error)=self.candidate(diff,effect){return RetainedWorkOutcome{result:Err(error),work:0}}let Some(binding)=self.binding.as_ref() else{return RetainedWorkOutcome{result:Err(ValueError::invariant("XLSX part binding absent")),work:0}};let Some(path)=self.path.as_mut() else{return RetainedWorkOutcome{result:Err(ValueError::invariant("XLSX path proof absent")),work:0}};path.advance(binding,snapshot,diff,effect)}
    /// ✅ Reports proof of the complete original path and edited node.
    pub fn path_is_proved(&self)->bool{self.path.as_ref().is_some_and(WorksheetPathNameProof::is_proved)}
    /// 📏 Quotes physical worksheet identity and the exact authored insertion projection.
    pub fn insertion_demand()->RetirementDemand{WorksheetPartBinding::insertion_demand::<XlsxSnapshot,XlsxDiff>()}
    /// ⛽ Quotes worksheet content-type verification and bounded insertion proof.
    pub fn insertion_work()->Result<u64,ValueError>{WorksheetPartBinding::insertion_work::<XlsxSnapshot,XlsxDiff>()?.checked_add(1).ok_or_else(||ValueError::invariant("XLSX insertion work overflow"))}
    /// 🪢 Borrows a unique physical worksheet insertion without asserting semantic readiness.
    pub fn project_insertion<'a>(&self,snapshot:RetainedCloneRef<'_,XlsxSnapshot>,diff:RetainedCloneRef<'a,XlsxDiff>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<(RetainedCloneRef<'a,XmlNode>,WorksheetChildInsertion,RetainedCloneProgress)>>{
        let before=effect.performed_work();let result=(||{self.candidate(diff,effect)?;if !self.name_is_proved()||!self.path_is_proved(){return Err(ValueError::invariant("XLSX worksheet path names are not proved"))}let binding=self.binding.as_ref().ok_or_else(||ValueError::invariant("XLSX part binding absent"))?;let demand=Self::insertion_demand();if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<Self::insertion_work()?{return Ok(None)}if !effect.performed(1)?{return Ok(None)}worksheet_content_type(snapshot.get(),binding)?;binding.project_insertion(snapshot,diff,effect).result})();RetainedWorkOutcome{result,work:effect.performed_work()-before}
    }
    /// 📏 Quotes the next actual commit owner or original alias admission.
    pub fn commit_demand(&self,snapshot:RetainedCloneRef<'_,XlsxSnapshot>,diff:RetainedCloneRef<'_,XlsxDiff>)->Result<RetirementDemand,ValueError>{let kind=self.path.as_ref().and_then(WorksheetPathNameProof::proved_shape).ok_or_else(||ValueError::invariant("XLSX worksheet path names are not proved"))?;self.commit.demand(snapshot,diff,kind)}
    /// ⛽ Quotes actual original projections and selected alias work.
    pub fn commit_work(&self,snapshot:RetainedCloneRef<'_,XlsxSnapshot>,diff:RetainedCloneRef<'_,XlsxDiff>)->Result<u64,ValueError>{
        self.commit_demand(snapshot,diff)?;
        let kind=self.path.as_ref().and_then(WorksheetPathNameProof::proved_shape).ok_or_else(close_changed)?;
        let work=self.commit.work(snapshot,diff,kind)?;
        work.checked_add(u64::from(work!=0)).ok_or_else(||ValueError::invariant("XLSX commit source work overflow"))
    }
    /// ⏭️ Admits the exact parent and edited-node aliases in separate paid turns.
    pub fn advance_commit_sources(&mut self,snapshot:RetainedCloneRef<'_,XlsxSnapshot>,diff:RetainedCloneRef<'_,XlsxDiff>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{
        let before=effect.performed_work();
        let result=(||{
            self.candidate(diff,effect)?;
            let demand=self.commit_demand(snapshot,diff)?;
            let work=self.commit_work(snapshot,diff)?;
            if work==0||!retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<work||!effect.performed(1)? {return Ok(None);}
            let binding=self.binding.as_ref().ok_or_else(||ValueError::invariant("XLSX part binding absent"))?;
            if !binding.authorizes_sources(snapshot,diff,effect)? {return Err(ValueError::invariant("XLSX part binding source changed"));}
            worksheet_content_type(snapshot.get(),binding)?;
            let kind=self.path.as_ref().and_then(WorksheetPathNameProof::proved_shape).ok_or_else(close_changed)?;
            self.commit.advance(binding,snapshot,diff,kind,effect).result
        })();
        RetainedWorkOutcome{result,work:effect.performed_work()-before}
    }

    fn compound_selected(&self)->bool {
        self.path.as_ref().and_then(WorksheetPathNameProof::proved_shape).is_some_and(|shape|shape.successor_anchor)
    }

    fn anchor_sources_ready(&self)->bool {
        self.anchor_sources.as_ref().is_some_and(|sources|sources.admission_lane()==WorksheetAnchorAdmissionLane::Complete)
    }

    fn anchor_admission_quote(
        &self,snapshot:RetainedCloneRef<'_,XlsxSnapshot>,diff:RetainedCloneRef<'_,XlsxDiff>,
    )->Result<(RetirementDemand,u64),ValueError>{
        use WorksheetAnchorAdmissionLane::*;
        let(mut child,work)=match self.anchor_sources.as_ref().map(WorksheetAnchorCommitSources::admission_lane){
            None=>(WorksheetAnchorCommitSources::birth_demand(),2),
            Some(Successor)=>{
                let mut demand=snapshot.binding_demand(&None::<RetainedCloneBinding>)?.ok_or_else(close_changed)?;
                demand.copy_bytes+=size_of::<Option<std::ptr::NonNull<XmlNode>>>();
                (demand,snapshot.binding_work_demand(&None::<RetainedCloneBinding>)?.checked_add(1).ok_or_else(close_changed)?)
            }
            Some(Patch)=>{
                let mut demand=diff.binding_demand(&None::<RetainedCloneBinding>)?.ok_or_else(close_changed)?;
                demand.copy_bytes+=size_of::<Option<std::ptr::NonNull<XmlNodeDiff>>>();
                (demand,diff.binding_work_demand(&None::<RetainedCloneBinding>)?.checked_add(1).ok_or_else(close_changed)?)
            }
            Some(Complete)=>return Err(close_changed()),
        };
        let projection=WorksheetPartBinding::compound_anchor_demand();
        child.copy_bytes=child.copy_bytes.checked_add(projection.copy_bytes).ok_or_else(close_changed)?;
        child.depth=child.depth.max(projection.depth);
        let work=work.checked_add(WorksheetPartBinding::compound_anchor_work::<XlsxSnapshot,XlsxDiff>()?).and_then(|work|work.checked_add(1)).ok_or_else(close_changed)?;
        Ok((child,work))
    }

    fn advance_anchor_sources(
        &mut self,snapshot:RetainedCloneRef<'_,XlsxSnapshot>,diff:RetainedCloneRef<'_,XlsxDiff>,effect:&mut RetainedAllocationEffect<'_>,
    )->RetainedWorkOutcome<Option<RetainedCloneProgress>>{
        let before=effect.performed_work();
        let result=(||{
            self.candidate(diff,effect)?;
            if !effect.performed(1)?{return Ok(None);}
            let binding=self.binding.as_ref().ok_or_else(close_changed)?;
            worksheet_content_type(snapshot.get(),binding)?;
            let Some((bound,projected))=binding.project_compound_anchor(snapshot,diff,effect).result? else{return Ok(None)};
            let child=match self.anchor_sources.as_mut(){
                Some(sources)=>sources.admit(&bound,effect).result,
                None=>WorksheetAnchorCommitSources::receive(&bound,&mut self.anchor_sources,effect).result,
            }.map_err(|error|{let total=projected.saturating_add(error.retained_progress());error.with_retained_progress(total)})?
                .ok_or_else(||close_changed().with_retained_progress(projected))?;
            Ok(Some(projected.checked_add(child)?))
        })();
        RetainedWorkOutcome{result,work:effect.performed_work()-before}
    }

    fn source_selection(&self)->Result<SourceSelection,ValueError>{
        use SourceSelection::*;
        Ok(match self.root.as_ref().map(|root|root.shape) {
            None=>Classify,
            Some(RootShape::Empty|RootShape::WorkbookCandidate|RootShape::ContentTypeEdit|RootShape::RelationshipEdit|RootShape::RelationshipOwnerInsertion|RootShape::RelationshipOwnerRemoval)=>Complete,
            Some(RootShape::Other|RootShape::WorksheetAppendCandidate)=>return Err(ValueError::invariant("XLSX root has no supported worksheet child edit")),
            Some(RootShape::WorksheetCandidate) if self.document().is_err()=>Source,
            Some(RootShape::WorksheetCandidate) if self.lookup.is_none()=>StartLookup,
            Some(RootShape::WorksheetCandidate) if self.binding.is_none()=>Lookup,
            Some(RootShape::WorksheetCandidate) if self.name.is_none()=>StartName,
            Some(RootShape::WorksheetCandidate) if !self.name_is_proved()=>Name,
            Some(RootShape::WorksheetCandidate) if self.path.is_none()=>StartPath,
            Some(RootShape::WorksheetCandidate) if !self.path_is_proved()=>Path,
            Some(RootShape::WorksheetCandidate) if self.compound_selected()&&!self.anchor_sources_ready()=>AnchorAliases,
            Some(RootShape::WorksheetCandidate) if self.commit_sources().is_none()=>CommitAliases,
            Some(RootShape::WorksheetCandidate)=>Complete,
        })
    }

    /// ✅ Reports completed original-source selection before candidate staging.
    pub fn source_selection_complete(&self)->bool{matches!(self.source_selection(),Ok(SourceSelection::Complete))}

    /// 📏 Quotes the next ordered immutable proof or creation of an original alias.
    pub fn source_selection_demand(&self,snapshot:RetainedCloneRef<'_,XlsxSnapshot>,diff:RetainedCloneRef<'_,XlsxDiff>)->Result<(RetirementDemand,u64),ValueError>{
        use SourceSelection::*;
        Ok(match self.source_selection()? {
            Classify=>(Self::classify_demand(),Self::classify_work()),
            Source=>(self.source_demand(diff)?,self.source_work(diff)?),
            StartLookup=>(Self::lookup_birth_demand(),2),
            Lookup=>(self.lookup_demand()?,2),
            StartName=>(Self::name_birth_demand(),2),
            Name=>(self.name_demand()?,1),
            StartPath=>(Self::path_birth_demand(),Self::path_birth_work()?),
            Path=>(self.path_demand()?,self.path_work()?),
            AnchorAliases=>self.anchor_admission_quote(snapshot,diff)?,
            CommitAliases=>(self.commit_demand(snapshot,diff)?,self.commit_work(snapshot,diff)?),
            Complete=>(RetirementDemand::default(),0),
        })
    }

    /// 🪢 Advances one source-selection phase or recovers its pending document reply.
    pub fn select_sources_into<'r>(&mut self,snapshot:RetainedCloneRef<'_,XlsxSnapshot>,diff:RetainedCloneRef<'_,XlsxDiff>,body:usize,maximum:u64,effect:&mut RetainedAllocationEffect<'_>,reply:RetainedReply<'r,RetainedDiffPreflightAdvance>,recover:bool)->Result<RetainedDone<'r,RetainedDiffPreflightAdvance>,ValueError>{
        use SourceSelection::*;
        let selected=self.source_selection()?;
        if recover&&matches!(selected,Source){return self.source_into(diff,body,maximum,effect,reply,true);}
        if recover{return Err(ValueError::invariant("XLSX source selection has no pending reply"));}
        let (demand,work)=self.source_selection_demand(snapshot,diff)?;
        if work==0||maximum<work||body<demand.copy_bytes||!retained_clone_grant_admits(effect.grant(),demand){
            return Ok(reply.complete(Ok(RetainedDiffPreflightAdvance::Progress(Default::default()))));
        }
        let result=match selected {
            Classify=>self.classify(diff,effect).result.map(|value|value.map(|(_,progress)|progress)),
            StartLookup=>self.begin_lookup(snapshot,diff,effect).result,
            Lookup=>self.advance_lookup(snapshot,diff,effect).result,
            StartName=>self.begin_name(snapshot,diff,effect).result,
            Name=>self.advance_name(snapshot,diff,effect).result,
            StartPath=>self.begin_path(snapshot,diff,effect).result,
            Path=>self.advance_path(snapshot,diff,effect).result,
            AnchorAliases=>self.advance_anchor_sources(snapshot,diff,effect).result,
            CommitAliases=>self.advance_commit_sources(snapshot,diff,effect).result,
            Source=>return self.source_into(diff,body,maximum,effect,reply,false),
            Complete=>return Err(ValueError::invariant("XLSX source selection changed")),
        };
        Ok(reply.complete(result.map(|progress|RetainedDiffPreflightAdvance::Progress(progress.unwrap_or_default())).map_err(Into::into)))
    }
    /// 📖 Lends the exact parent and authored aliases after both native admissions settle.
    pub fn commit_sources(&self)->Option<&WorksheetCommitSources>{self.commit.ready()}
    /// 📏 Lends the same proved aliases and stationary candidate for commit quotes.
    pub fn candidate_parts_ref(&self)->Option<(&WorksheetCommitSources,&WorksheetCandidateFrontier)>{
        Some((self.commit.ready()?,&self.candidate))
    }
    /// 🪴 Lends the proved original aliases with their resident paid candidate frontier.
    pub fn candidate_parts(&mut self)->Option<(&WorksheetCommitSources,&mut WorksheetCandidateFrontier)>{let sources=self.commit.ready()?;Some((sources,&mut self.candidate))}
    fn verify_candidate_diff(&self,diff:RetainedCloneRef<'_,XlsxDiff>)->Result<(),ValueError>{
        if self.root.as_ref().is_some_and(|root|root.shape==RootShape::WorksheetCandidate&&root.source==diff.reference_identity()){
            Ok(())
        }else{Err(ValueError::invariant("XLSX worksheet candidate is not selected"))}
    }

    /// 🧭 Quotes the next selected worksheet preflight turn through actual indexed admission.
    pub fn worksheet_preflight_quote(&self,snapshot:RetainedCloneRef<'_,XlsxSnapshot>,diff:RetainedCloneRef<'_,XlsxDiff>,body:usize,maximum:u64)->Result<(WorksheetPreflightStage,RetirementDemand,u64),ValueError>{
        use WorksheetPreflightStage::*;
        if !self.source_selection_complete(){
            let(demand,work)=self.source_selection_demand(snapshot,diff)?;
            return Ok((SourceSelection,demand,work));
        }
        let(_,candidate)=self.candidate_parts_ref().ok_or_else(close_changed)?;
        if self.capture_rejection_selected(){
            let(demand,work)=self.capture_rejection_quote(diff)?;
            return Ok((CaptureRejection,demand,work));
        }
        if candidate.capture_drain_selected()?{
            let(demand,work)=candidate.capture_drain_quote(body)?;
            return Ok((CaptureDrain,demand,work));
        }
        if candidate.capture_is_accepted(){
            let(demand,work)=self.indexed_preflight_quote(diff)?;
            return Ok((Indexed,demand,work));
        }
        if matches!(candidate.capture_prefix_stage(),WorksheetCapturePrefixStage::ReceiverActive){
            self.verify_candidate_diff(diff)?;
            if self.capture_metadata.selected_operation().is_some(){
                let(operation,demand,work)=self.capture_metadata_quote(diff)?;
                return Ok((Receive(WorksheetCaptureReceiveStage::Metadata(operation)),demand,work));
            }
            let(stage,demand,work)=candidate.capture_receiver().receive_quote()?;
            if matches!(stage,WorksheetCaptureReceiveStage::Metadata(_)){
                let(operation,demand,work)=self.capture_metadata_quote(diff)?;
                return Ok((Receive(WorksheetCaptureReceiveStage::Metadata(operation)),demand,work));
            }
            return Ok((Receive(stage),demand,work));
        }
        let(demand,work)=self.capture_preflight_quote(diff,body,maximum)?;
        Ok((CapturePrefix,demand,work))
    }

    /// ▶️ Drives the worksheet preflight on its selected original effect and decoder.
    pub fn worksheet_preflight_into<'r>(
        &mut self,snapshot:RetainedCloneRef<'_,XlsxSnapshot>,diff:RetainedCloneRef<'_,XlsxDiff>,body:usize,maximum:u64,
        effect:&mut RetainedAllocationEffect<'_>,receiving:&mut semio_framework_value::native_decoding::NativeDecodeControl<'_>,
        reply:RetainedReply<'r,RetainedDiffPreflightAdvance>,recover:bool,
    )->Result<RetainedDone<'r,RetainedDiffPreflightAdvance>,ValueError>{
        use WorksheetCaptureReceiveStage::{Acknowledgement,Metadata,Semantic,TransferSemanticFailure};
        use WorksheetPreflightStage::{CaptureDrain,CapturePrefix,CaptureRejection,Indexed,Receive,SourceSelection};
        let stage=if recover&&!self.source.flight.idle(){
            SourceSelection
        }else if recover&&self.candidate.capture_drain_pending(){
            CaptureDrain
        }else if recover&&self.candidate.capture_prefix_pending(){
            CapturePrefix
        }else{
            let(stage,demand,work)=self.worksheet_preflight_quote(snapshot,diff,body,maximum)?;
            let incremental=match stage{
                CaptureDrain|Indexed|Receive(TransferSemanticFailure)=>false,
                Receive(Metadata(_))=>self.capture_metadata.failure_transfer_quote()?.is_none(),
                _=>true,
            };
            if !recover&&((incremental&&body<demand.copy_bytes)||work>maximum||effect.remaining_work_units()?<work||!retained_clone_grant_admits(effect.grant(),demand)){
                return Ok(reply.complete(Ok(RetainedDiffPreflightAdvance::Progress(Default::default()))));
            }
            stage
        };
        let before=effect.performed_work();
        let native_before=receiving.actual_work();
        let (progress,native_work,pending)=match stage{
            SourceSelection=>return self.select_sources_into(snapshot,diff,body,maximum,effect,reply,recover),
            CapturePrefix=>return self.capture_preflight_into(diff,body,maximum,effect,reply,recover),
            CaptureDrain=>{
                self.candidate(diff,effect)?;
                let(sources,candidate)=self.candidate_parts().ok_or_else(close_changed)?;
                let(birth,control)=candidate.capture_drain_control()?;
                if birth{return Err(close_changed())}
                return if control{
                    receiving.with_retirement::<_,ValueError>(effect.grant(),|retirement|retirement.with_original_close(|loan|
                        candidate.capture_drain_preflight_into(sources,Some(loan),body,maximum,effect,reply,recover)))
                }else{candidate.capture_drain_preflight_into(sources,None,body,maximum,effect,reply,recover)};
            }
            Indexed if !recover=>return self.indexed_preflight_into(diff,maximum,effect,reply),
            Indexed=>return Err(close_changed()),
            CaptureRejection=>{
                let turn=self.advance_capture_rejection(diff,body,maximum,effect,receiving);
                let native_work=turn.as_ref().map_or_else(|_|receiving.actual_work().saturating_sub(native_before),|turn|turn.native_work);
                let work=(effect.performed_work()-before).checked_add(native_work)
                    .ok_or_else(||ValueError::invariant("XLSX rejected preflight Work overflow"))?;
                let status=turn.as_ref().ok().map(|turn|turn.status);
                let result=turn.and_then(|turn|{
                    if turn.status==WorksheetMetadataDriveStatus::Refused{
                        Err(close_changed().with_retained_progress(turn.progress))
                    }else{
                        Ok(RetainedCloneStep::Progress(turn.progress))
                    }
                }).map_err(Into::into);
                let result=protocol::retained_settle(effect,before,result,work).result;
                return Ok(match result{
                    Ok(_) if status==Some(WorksheetMetadataDriveStatus::Pending)=>reply.pending(),
                    Ok(step) if status==Some(WorksheetMetadataDriveStatus::Complete)=>reply.complete(Ok(RetainedDiffPreflightAdvance::Ready(step.progress(),false))),
                    result=>reply.complete(result.map(|step|RetainedDiffPreflightAdvance::Progress(step.progress()))),
                });
            }
            Receive(Metadata(_)) if self.capture_metadata.failure_transfer_quote()?.is_some()=>{
                self.candidate(diff,effect)?;
                let turn=self.transfer_capture_metadata_failure(effect);
                return Ok(reply.complete(turn.result.map(|progress|match progress{
                    Some(progress)=>RetainedDiffPreflightAdvance::Ready(progress,false),
                    None=>RetainedDiffPreflightAdvance::Progress(Default::default()),
                }).map_err(Into::into)));
            }
            Receive(Metadata(_))=>match self.capture_receiver_metadata(diff,body,maximum,effect,receiving){
                Ok(turn)=>{
                    use WorksheetMetadataDriveStatus::*;
                    let progress=if turn.status==Refused{Err(close_changed())}else{Ok(turn.progress)};
                    (progress,turn.native_work,turn.status==Pending)
                }
                Err(error)=>(Err(error),receiving.actual_work().saturating_sub(native_before),false),
            },
            Receive(Semantic|Acknowledgement)=>return Err(ValueError::invariant("worksheet capture requires its own native preflight turn")),
            Receive(TransferSemanticFailure) if !recover=>{
                self.candidate(diff,effect)?;
                let turn=self.candidate.retain_capture_failure(effect);
                return Ok(reply.complete(turn.result.map(|step|match step{
                    RetainedCloneStep::Progress(progress)=>RetainedDiffPreflightAdvance::Progress(progress),
                    RetainedCloneStep::Complete(progress)=>RetainedDiffPreflightAdvance::Ready(progress,false),
                }).map_err(Into::into)));
            }
            Receive(TransferSemanticFailure)=>return Err(close_changed()),

            Receive(_) if !recover=>{
                let turn=self.capture_receiver_local(diff,body,maximum,effect);
                (turn.result.map(|value|value.unwrap_or_default()),0,false)
            }
            Receive(_)=>return Err(close_changed()),
        };
        let work=(effect.performed_work()-before).checked_add(native_work)
            .ok_or_else(||ValueError::invariant("XLSX preflight Work overflow"))?;
        let result=protocol::retained_settle(effect,before,progress.map(RetainedCloneStep::Progress).map_err(Into::into),work).result;
        Ok(match result{
            Ok(_) if pending=>reply.pending(),
            result=>reply.complete(result.map(|step|RetainedDiffPreflightAdvance::Progress(step.progress()))),
        })
    }

    /// 📏 Quotes the fresh source-bound clone prefix before native capture acknowledgement.
    pub fn capture_preflight_quote(&self,diff:RetainedCloneRef<'_,XlsxDiff>,body:usize,maximum:u64)->Result<(RetirementDemand,u64),ValueError>{
        self.verify_candidate_diff(diff)?;
        let(sources,candidate)=self.candidate_parts_ref().ok_or_else(close_changed)?;
        candidate.capture_preparation_quote(sources,body,maximum)
    }

    /// 🧵 Drives or recovers the resident original alias and clone prefix for this diff.
    pub fn capture_preflight_into<'r>(&mut self,diff:RetainedCloneRef<'_,XlsxDiff>,body:usize,maximum:u64,effect:&mut RetainedAllocationEffect<'_>,reply:RetainedReply<'r,RetainedDiffPreflightAdvance>,recover:bool)->Result<RetainedDone<'r,RetainedDiffPreflightAdvance>,ValueError>{
        self.candidate(diff,effect)?;
        let(sources,candidate)=self.candidate_parts().ok_or_else(close_changed)?;
        candidate.capture_preparation_into(sources,body,maximum,effect,reply,recover)
    }

    /// 📏 Quotes the next owned metadata action before selecting a fresh receiver operation.
    fn capture_metadata_quote(&self,diff:RetainedCloneRef<'_,XlsxDiff>)->Result<(WorksheetCaptureMetadata,RetirementDemand,u64),ValueError>{
        self.verify_candidate_diff(diff)?;
        let operation=if let Some(operation)=self.capture_metadata.selected_operation(){
            operation
        }else{
            let(_,candidate)=self.candidate_parts_ref().ok_or_else(close_changed)?;
            let WorksheetCaptureReceiveStage::Metadata(operation)=candidate.capture_receiver().receive_stage()? else{return Err(close_changed())};
            operation
        };
        let(demand,work)=if let Some(quote)=self.capture_metadata.failure_transfer_quote()?{
            quote
        }else if self.capture_metadata.stage()?==WorksheetMetadataDriveStage::Complete{
            (WorksheetMetadataDrive::finish_demand(),1)
        }else{
            self.capture_metadata.demand()?
        };
        Ok((operation,demand,work))
    }

    fn transfer_capture_metadata_failure(&mut self,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{
        let selected=self.commit.ready().ok_or_else(close_changed).and_then(|sources|self.candidate.capture_refusal_parts(sources,effect));
        match selected{
            Ok((receiver,destination))=>self.capture_metadata.transfer_failure(receiver,destination,effect),
            Err(error)=>RetainedWorkOutcome{result:Err(error),work:0},
        }
    }

    /// 🧾 Drives or retires the same original metadata operation through its accepted Post.
    pub fn capture_receiver_metadata(
        &mut self,diff:RetainedCloneRef<'_,XlsxDiff>,body:usize,maximum:u64,effect:&mut RetainedAllocationEffect<'_>,
        receiving:&mut semio_framework_value::native_decoding::NativeDecodeControl<'_>,
    )->Result<WorksheetMetadataDriveStep,ValueError>{
        self.candidate(diff,effect)?;
        let(operation,demand,work)=self.capture_metadata_quote(diff)?;
        if body<demand.copy_bytes||work>maximum||effect.remaining_work_units()?<work||!retained_clone_grant_admits(effect.grant(),demand){
            return Ok(WorksheetMetadataDriveStep{status:WorksheetMetadataDriveStatus::Denied,local_work:0,native_work:0,progress:Default::default()});
        }
        if self.capture_metadata.control_selected()?{return Err(ValueError::invariant("worksheet metadata requires its own native preflight turn"));}
        if self.capture_metadata.stage()?==WorksheetMetadataDriveStage::Complete{
            let completion=self.capture_metadata.finish(effect);
            let progress=completion.result?.ok_or_else(close_changed)?;
            return Ok(WorksheetMetadataDriveStep{status:WorksheetMetadataDriveStatus::Complete,local_work:completion.work,native_work:0,progress});
        }
        self.capture_metadata.advance(operation,self.candidate.capture_receiver_mut(),receiving,maximum,effect)
    }

    fn capture_rejection_selected(&self)->bool{
        self.capture_rejection.original_retry_selected(&self.capture_metadata)
            ||!self.capture_rejection.terminal_is_empty()
            ||self.capture_metadata.stage().is_ok_and(|stage|stage==WorksheetMetadataDriveStage::Post(WorksheetMetadataPostStage::OriginalRefused))
    }

    fn capture_rejection_quote(&self,diff:RetainedCloneRef<'_,XlsxDiff>)->Result<(RetirementDemand,u64),ValueError>{
        self.verify_candidate_diff(diff)?;
        self.capture_rejection_frontier()
    }

    fn capture_rejection_frontier(&self)->Result<(RetirementDemand,u64),ValueError>{
        if !self.capture_rejection_selected(){return Err(close_changed());}
        if self.capture_rejection.stage()==WorksheetMetadataRejectionStage::Complete{
            Ok((WorksheetMetadataRejectionDrive::finish_demand(),1))
        }else{
            self.capture_rejection.demand(&self.capture_metadata)
        }
    }

    fn advance_capture_rejection(
        &mut self,diff:RetainedCloneRef<'_,XlsxDiff>,body:usize,maximum:u64,effect:&mut RetainedAllocationEffect<'_>,
        receiving:&mut semio_framework_value::native_decoding::NativeDecodeControl<'_>,
    )->Result<WorksheetMetadataDriveStep,ValueError>{
        self.candidate(diff,effect)?;
        let(demand,work)=self.capture_rejection_quote(diff)?;
        if body<demand.copy_bytes||work>maximum||effect.remaining_work_units()?<work||!retained_clone_grant_admits(effect.grant(),demand){
            return Ok(WorksheetMetadataDriveStep{status:WorksheetMetadataDriveStatus::Denied,local_work:0,native_work:0,progress:Default::default()});
        }
        if self.capture_rejection.control_selected(&self.capture_metadata)?{return Err(ValueError::invariant("worksheet rejection requires its own native preflight turn"));}
        if self.capture_rejection.stage()==WorksheetMetadataRejectionStage::Complete{
            let turn=self.capture_rejection.finish(effect);
            let progress=turn.result?.ok_or_else(close_changed)?;
            return Ok(WorksheetMetadataDriveStep{status:WorksheetMetadataDriveStatus::Complete,local_work:turn.work,native_work:0,progress});
        }
        let sources=self.commit.ready().ok_or_else(close_changed)?;
        let(receiver,destination)=self.candidate.capture_refusal_parts(sources,effect)?;
        self.capture_rejection.advance(&mut self.capture_metadata,receiver,destination,receiving,maximum,effect)
    }

    fn recover_capture_rejection(&mut self,control:&mut semio_framework_value_native_decoding_loan::NativeRetirementDecodeControl<'_, '_>)->Result<RetainedCloneProgress,ValueError>{
        let(demand,work)=self.capture_rejection_frontier()?;
        if self.capture_rejection.control_selected(&self.capture_metadata)?{
            return Ok(self.capture_rejection.advance_control_retirement(&mut self.capture_metadata,self.candidate.capture_receiver_mut(),control)?.progress);
        }
        let turn=control.with_original_effect_retirement_reported(demand,work,|control,effect|->Result<RetainedCloneProgress,ValueError>{
            if self.capture_rejection.stage()==WorksheetMetadataRejectionStage::Complete{
                return Ok(self.capture_rejection.finish(effect).result?.unwrap_or_default());
            }
            let sources=self.commit.ready().ok_or_else(close_changed)?;
            let(receiver,destination)=self.candidate.capture_refusal_parts(sources,effect)?;
            let step=self.capture_rejection.advance_retirement(&mut self.capture_metadata,receiver,destination,control,work,effect)?;
            if step.status==WorksheetMetadataDriveStatus::Refused{return Err(close_changed().with_retained_progress(step.progress));}
            Ok(step.progress)
        })?;
        match turn{Some((result,_))=>result,None=>Ok(Default::default())}
    }

    /// 🛰️ Advances the selected native receiver on the same issued root and source controller.
    pub fn capture_receiver_control(
        &mut self,diff:RetainedCloneRef<'_,XlsxDiff>,
        receiving:&mut semio_framework_value::native_decoding::NativeDecodeControl<'_>,
    )->Result<semio_framework_value::native_decoding::NativeReceivingEffectState,ValueError>{
        self.verify_candidate_diff(diff)?;
        if !self.capture_metadata.terminal_is_empty()||self.capture_rejection_selected(){return Err(close_changed());}
        let(sources,candidate)=self.candidate_parts().ok_or_else(close_changed)?;
        candidate.capture_receiver_mut().advance_receiving(sources,receiving)
    }

    /// 📤 Advances the selected paid local receiver step, including return of the authenticated clone.
    pub fn capture_receiver_local(&mut self,diff:RetainedCloneRef<'_,XlsxDiff>,body:usize,maximum:u64,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{
        let before=effect.performed_work();
        let result=(||{
            self.candidate(diff,effect)?;
            if !self.capture_metadata.terminal_is_empty()||self.capture_rejection_selected(){return Err(close_changed());}
            let(sources,candidate)=self.candidate_parts().ok_or_else(close_changed)?;
            let(stage,demand,work)=candidate.capture_receiver().receive_quote()?;
            if body<demand.copy_bytes||work>maximum||effect.remaining_work_units()?<work||!retained_clone_grant_admits(effect.grant(),demand){
                return Ok(None);
            }
            if stage==WorksheetCaptureReceiveStage::Handback{
                candidate.handback_capture_receiver(sources,effect).result
            }else{
                candidate.capture_receiver_mut().advance_local(sources,effect).result
            }
        })();
        RetainedWorkOutcome{result,work:effect.performed_work()-before}
    }

    /// 📐 Quotes the selected indexed preflight against the same issued root diff.
    pub fn indexed_preflight_quote(&self,diff:RetainedCloneRef<'_,XlsxDiff>)->Result<(RetirementDemand,u64),ValueError>{
        self.verify_candidate_diff(diff)?;
        if !self.capture_metadata.terminal_is_empty()||self.capture_rejection_selected(){return Err(close_changed());}
        let(_,candidate)=self.candidate_parts_ref().ok_or_else(close_changed)?;
        if self.compound_selected()&&candidate.indexed_preparation_ready(){
            return self.anchor.preflight_quote();
        }
        candidate.indexed_preparation_quote()
    }

    /// ✅ Publishes native preflight readiness only after the actual indexed plan is admitted.
    pub fn indexed_preflight_into<'r>(&mut self,diff:RetainedCloneRef<'_,XlsxDiff>,maximum:u64,effect:&mut RetainedAllocationEffect<'_>,reply:RetainedReply<'r,RetainedDiffPreflightAdvance>)->Result<RetainedDone<'r,RetainedDiffPreflightAdvance>,ValueError>{
        self.candidate(diff,effect)?;
        let(demand,work)=self.indexed_preflight_quote(diff)?;
        if work>maximum||effect.remaining_work_units()?<work||!retained_clone_grant_admits(effect.grant(),demand){
            return Ok(reply.complete(Ok(RetainedDiffPreflightAdvance::Progress(Default::default()))));
        }
        let compound=self.compound_selected();
        let sources=self.commit.ready().ok_or_else(close_changed)?;
        let use_anchor=compound&&self.candidate.indexed_preparation_ready();
        let turn=if use_anchor {
            let bound=sources.compound(self.anchor_sources.as_ref().ok_or_else(close_changed)?)?;
            let edit=self.candidate.insertion_mut().ok_or_else(close_changed)?;
            self.anchor.preflight(&bound,edit,effect)
        }else{
            self.candidate.prepare_indexed_candidate(sources,effect)
        };
        Ok(reply.complete(turn.result.map(|step|match step{
            RetainedCloneStep::Complete(progress) if !compound||use_anchor=>RetainedDiffPreflightAdvance::Ready(progress,true),
            RetainedCloneStep::Complete(progress)|RetainedCloneStep::Progress(progress)=>RetainedDiffPreflightAdvance::Progress(progress),
        }).map_err(Into::into)))
    }

    /// 📏 Quotes the selected central-apply turn on the admitted worksheet sources.
    pub fn worksheet_commit_quote(&self,diff:RetainedCloneRef<'_,XlsxDiff>,body:usize,maximum:u64)->Result<(RetirementDemand,u64),ValueError>{
        self.verify_candidate_diff(diff)?;
        let(sources,candidate)=self.candidate_parts_ref().ok_or_else(close_changed)?;
        if self.compound_selected()&&!self.anchor.applied(){
            let bound=sources.compound(self.anchor_sources.as_ref().ok_or_else(close_changed)?)?;
            return self.anchor.commit_quote(&bound,body,maximum);
        }
        candidate.physical_commit_quote(sources,body,maximum)
    }

    /// 🧱 Advances central-authorized physical application under the original worksheet source.
    pub fn worksheet_commit_into<'r>(
        &mut self,diff:RetainedCloneRef<'_,XlsxDiff>,original:RetainedCloneRef<'_,XlsxSnapshot>,post:&mut XlsxSnapshot,
        body:usize,maximum:u64,effect:&mut RetainedAllocationEffect<'_>,_:protocol::ApplyCapability,
        reply:RetainedReply<'r,RetainedCloneStep>,recover:bool,close:Option<&mut OriginalRetirementCloseLoan<'_>>,
    )->Result<RetainedDone<'r,RetainedCloneStep>,ValueError>{
        self.candidate(diff,effect)?;
        let sources=self.commit.ready().ok_or_else(close_changed)?;
        if self.compound_selected()&&!self.anchor.applied(){
            let bound=sources.compound(self.anchor_sources.as_ref().ok_or_else(close_changed)?)?;
            let edit=self.candidate.insertion_mut().ok_or_else(close_changed)?;
            return self.anchor.drive_into(&bound,edit,body,maximum,effect,reply.progress(),recover,false,close);
        }
        self.candidate.advance_physical_commit_into(sources,original,post,body,maximum,effect,reply,recover,close)
    }

    /// 🧾 Acknowledges or recovers the exact physical Post through the admitted worksheet root.
    pub fn acknowledge_worksheet_commit_post(
        &mut self,diff:RetainedCloneRef<'_,XlsxDiff>,original:RetainedCloneRef<'_,XlsxSnapshot>,post:&mut XlsxSnapshot,
        proof:&semio_framework_value::native_decoding::OriginalConstructionPostProof<'_>,
        effect:&mut RetainedAllocationEffect<'_>,recover:bool,
    )->RetainedWorkOutcome<Option<RetainedCloneProgress>>{
        let result=self.candidate(diff,effect).and_then(|_|self.candidate_parts().ok_or_else(close_changed));
        match result{
            Ok((sources,candidate))=>candidate.acknowledge_commit_post(sources,original,post,proof,effect,recover),
            Err(error)=>RetainedWorkOutcome{result:Err(error),work:0},
        }
    }

    /// 📏 Quotes sealing the original commit aliases.
    pub fn commit_close_demand(&self)->RetirementDemand{self.commit.begin_close_demand()}
    /// ⛽ Quotes sealing the original commit-alias owner.
    pub fn commit_close_work(&self)->u64{self.commit.begin_close_work()}
    /// 🛑 Begins ordered original commit-alias closure.
    pub fn begin_commit_close(&mut self,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{if !self.candidate.terminal_is_empty()||!self.anchor.terminal_is_empty()||self.anchor_sources.is_some(){return RetainedWorkOutcome{result:Err(ValueError::invariant("XLSX candidate children still owned")),work:0}}self.commit.begin_close(effect)}
    /// ♻️ Returns the next native alias for its original retirement protocol.
    pub fn commit_retirement(&mut self,effect:&RetainedAllocationEffect<'_>)->Result<Option<&mut RetainedOwnedProjectionAdmission<XmlNode>>,ValueError>{self.commit.retirement(effect)}
    /// 📏 Quotes return of the empty commit owner.
    pub fn commit_finish_demand(&self)->RetirementDemand{self.commit.finish_demand()}
    /// ♻️ Returns commit metadata only after both aliases have closed.
    pub fn finish_commit_close(&mut self,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{self.commit.finish(effect)}
    /// 📏 Quotes the next metadata owner in physical proof closure.
    pub fn binding_retirement_demand(&self)->RetirementDemand{let copy_bytes=if self.path.is_some(){size_of::<Option<WorksheetPathNameProof>>()}else if self.name.is_some(){size_of::<Option<WorksheetRootNameProof>>()}else if self.binding.is_some(){size_of::<Option<WorksheetPartBinding>>()}else if self.lookup.is_some(){size_of::<Option<WorksheetPartLookup>>()}else{0};RetirementDemand{copy_bytes,depth:usize::from(copy_bytes!=0),..Default::default()}}
    /// ♻️ Returns the binding before its exhausted lookup owner, under their original issuer.
    pub fn retire_binding(&mut self,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{
        if !self.commit.terminal_is_empty()||!self.anchor.terminal_is_empty()||self.anchor_sources.is_some(){return RetainedWorkOutcome{result:Err(ValueError::invariant("XLSX commit aliases still owned")),work:0}}
        if self.path.is_some(){return WorksheetPathNameProof::retire(&mut self.path,effect)}
        if self.name.is_some(){return WorksheetRootNameProof::retire(&mut self.name,effect)}
        let before=effect.performed_work();let result=(||{let demand=self.binding_retirement_demand();if demand.copy_bytes==0{return Ok(None)}let root=self.root.as_ref().ok_or_else(||ValueError::invariant("XLSX root witness absent"))?;if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<1{return Ok(None)}if !effect.performed(1)?{return Ok(None)}if effect.work_source_turn().ok_or_else(||ValueError::invariant("XLSX binding retirement requires original Source"))?.issuer()!=root.issuer{return Err(ValueError::invariant("XLSX binding retirement source changed"))}if self.binding.is_some(){self.binding=None}else{self.lookup=None}Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))})();RetainedWorkOutcome{result,work:effect.performed_work()-before}
    }
    /// ♻️ Returns the owned native alias for its original-source close protocol.
    pub fn document_retirement(&mut self)->Option<&mut RetainedOwnedProjectionAdmission<RetainedXmlDiff>>{(self.commit.terminal_is_empty()&&self.path.is_none()&&self.name.is_none()&&self.lookup.is_none()&&self.binding.is_none()&&self.source.flight.idle()).then_some(&mut self.source.document)}
    /// ♻️ Retires the witness after its native document alias has closed.
    pub fn retire_source(&mut self,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{if !self.commit.terminal_is_empty()||self.path.is_some()||self.name.is_some()||self.lookup.is_some()||self.binding.is_some()||!self.source.flight.idle()||!self.source.document.terminal_is_empty(){return RetainedWorkOutcome{result:Err(ValueError::invariant("XLSX document source is still owned")),work:0}}SparseDiffModification::retire(&mut self.source.witness,effect)}
    /// ♻️ Returns the root witness after its selected source has closed.
    pub fn retire_root(&mut self,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{
        let before=effect.performed_work();let result=(||{if !self.commit.terminal_is_empty()||self.path.is_some()||self.name.is_some()||self.lookup.is_some()||self.binding.is_some()||!self.source.terminal_is_empty(){return Err(ValueError::invariant("XLSX root source is still owned"))}let Some(root)=self.root.as_ref() else{return Ok(None)};let demand=Self::classify_demand();if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<1{return Ok(None)}if !effect.performed(1)?{return Ok(None)}if effect.work_source_turn().ok_or_else(||ValueError::invariant("XLSX root retirement requires original Source"))?.issuer()!=root.issuer{return Err(ValueError::invariant("XLSX root retirement source changed"))}self.root=None;Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))})();RetainedWorkOutcome{result,work:effect.performed_work()-before}
    }
    fn source_close(&self)->Result<SourceClose,ValueError>{
        if self.capture_rejection_selected()||!self.source.flight.idle(){return Err(close_changed());}
        Ok(if self.capture_metadata.failure_transfer_quote()?.is_some(){SourceClose::CaptureMetadataFailure}
        else if !self.capture_metadata.terminal_is_empty(){SourceClose::CaptureMetadata}
        else if !self.anchor.terminal_is_empty(){SourceClose::AnchorCandidate}
        else if !self.candidate.terminal_is_empty(){SourceClose::Candidate}
        else if let Some(anchor)=self.anchor_sources.as_ref(){
            if !anchor.is_closing(){SourceClose::SealAnchor}
            else if anchor.retirement_alias().is_some(){SourceClose::AnchorAlias}
            else{SourceClose::AnchorMetadata}
        }
        else if self.commit_close_work()!=0{SourceClose::SealCommit}
        else if self.commit.retirement_alias().is_some(){SourceClose::CommitAlias}
        else if !self.commit.terminal_is_empty(){SourceClose::CommitMetadata}
        else if self.binding_retirement_demand().copy_bytes!=0{SourceClose::WorksheetProof}
        else if !self.source.document.terminal_is_empty(){SourceClose::Document}
        else if self.source.witness.is_some(){SourceClose::DiffWitness}
        else if self.root.is_some(){SourceClose::RootWitness}
        else{SourceClose::Complete})
    }

    /// 📏 Quotes exactly the next original alias or metadata close operation.
    pub fn source_close_quote(&self,body:usize)->Result<WorksheetSourceCloseQuote,ValueError>{
        use SourceClose::*;
        Ok(match self.source_close()? {
            CaptureMetadataFailure=>{let(demand,work)=self.capture_metadata.failure_transfer_quote()?.ok_or_else(close_changed)?;WorksheetSourceCloseQuote::local(demand,work)},
            CaptureMetadata=>{let(demand,work)=self.capture_metadata.cancel_unstarted_quote()?;WorksheetSourceCloseQuote::local(demand,work)}
            AnchorCandidate=>{
                let(demand,work)=self.anchor.close_quote(body)?;
                let(original_birth,original_control)=self.anchor.control(true)?;
                WorksheetSourceCloseQuote{demand,work,original_birth,original_control}
            }
            SealAnchor=>WorksheetSourceCloseQuote::local(WorksheetAnchorCommitSources::begin_close_demand(),2),
            AnchorAlias=>return match self.anchor_sources.as_ref().and_then(WorksheetAnchorCommitSources::retirement_alias).ok_or_else(close_changed)? {
                WorksheetAnchorAlias::Patch(alias)=>WorksheetSourceCloseQuote::alias(alias,body),
                WorksheetAnchorAlias::Successor(alias)=>WorksheetSourceCloseQuote::alias(alias,body),
            },
            AnchorMetadata=>WorksheetSourceCloseQuote::local(WorksheetAnchorCommitSources::birth_demand(),1),
            Candidate=>{
                let (demand,work)=self.candidate.candidate_close_quote(body)?;
                let (original_birth,original_control)=self.candidate.candidate_close_control()?;
                WorksheetSourceCloseQuote{demand,work,original_birth,original_control}
            }
            SealCommit=>WorksheetSourceCloseQuote::local(self.commit_close_demand(),self.commit_close_work()),
            CommitAlias=>return WorksheetSourceCloseQuote::alias(self.commit.retirement_alias().ok_or_else(close_changed)?,body),
            CommitMetadata=>WorksheetSourceCloseQuote::local(self.commit_finish_demand(),1),
            WorksheetProof=>WorksheetSourceCloseQuote::local(self.binding_retirement_demand(),1),
            Document=>return WorksheetSourceCloseQuote::alias(&self.source.document,body),
            DiffWitness=>WorksheetSourceCloseQuote::local(SparseDiffModification::birth_demand(),2),
            RootWitness=>WorksheetSourceCloseQuote::local(Self::classify_demand(),1),
            Complete=>WorksheetSourceCloseQuote::local(Default::default(),0),
        })
    }

    /// 👶 Advances only the selected alias's original retirement birth.
    pub fn close_sources_birth(&mut self,original:&mut OriginalRetirementCloseLoan<'_>,grant:RetainedCloneGrant)->OriginalRetirementPoll{
        match self.source_close() {
            Ok(SourceClose::AnchorCandidate)=>return self.anchor.close_original_birth(original,grant,true),
            Ok(SourceClose::AnchorAlias)=>{
                if let Some(poll)=self.anchor_sources.as_mut().and_then(|owner|owner.retirement_birth(original,grant)){return poll;}
            }
            Ok(SourceClose::Candidate)=>return self.candidate.close_candidate_birth(original,grant),
            Ok(SourceClose::CommitAlias)=>{
                if let Some(poll)=self.commit.retirement_birth(original,grant){return poll;}
            }
            Ok(SourceClose::Document) if self.source.document.requires_original_birth()=>
                return self.source.document.close_original_birth_step(original,grant),
            _=>{}
        }
        RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(close_changed().into()),work:0})
    }

    /// ♻️ Returns one owned alias or witness under its original source, including pending alias recovery.
    pub fn close_sources_into<'r>(&mut self,original:Option<&mut OriginalRetirementCloseLoan<'_>>,body:usize,maximum:u64,effect:&mut RetainedAllocationEffect<'_>,reply:RetainedReply<'r,RetainedCloneStep>,recover:bool)->Result<RetainedDone<'r,RetainedCloneStep>,ValueError>{
        use SourceClose::*;
        let stage=self.source_close()?;
        if matches!(stage,Complete)&&!recover{return Ok(reply.complete(Ok(RetainedCloneStep::Complete(Default::default()))));}
        let issuer=self.root.as_ref().map(|root|root.issuer).ok_or_else(close_changed)?;
        if effect.work_source_turn().map(|turn|turn.issuer())!=Some(issuer){return Err(close_changed());}
        if !recover {
            let quote=self.source_close_quote(body)?;
            if quote.original_birth{return Err(close_changed());}
            if (!matches!(stage,CaptureMetadataFailure|Candidate|AnchorCandidate)&&body<quote.demand.copy_bytes)||maximum<quote.work||!retained_clone_grant_admits(effect.grant(),quote.demand){
                return Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default()))));
            }
        }
        if matches!(stage,AnchorCandidate){
            let bound=self.commit.ready().ok_or_else(close_changed)?
                .compound(self.anchor_sources.as_ref().ok_or_else(close_changed)?)?;
            let edit=self.candidate.insertion_mut().ok_or_else(close_changed)?;
            return self.anchor.drive_into(&bound,edit,body,maximum,effect,reply.progress(),recover,true,original);
        }
        if matches!(stage,AnchorAlias){
            return match self.anchor_sources.as_mut().ok_or_else(close_changed)?.retirement(effect)?.ok_or_else(close_changed)?{
                WorksheetAnchorAliasMut::Patch(alias)=>close_alias_into(alias,original,body,effect,reply,recover),
                WorksheetAnchorAliasMut::Successor(alias)=>close_alias_into(alias,original,body,effect,reply,recover),
            };
        }
        if matches!(stage,Candidate){
            let(sources,candidate)=self.candidate_parts().ok_or_else(close_changed)?;
            return candidate.close_candidate_into(sources,original,body,maximum,effect,reply.progress(),recover);
        }
        if matches!(stage,CommitAlias){
            return close_alias_into(self.commit_retirement(effect)?.ok_or_else(close_changed)?,original,body,effect,reply,recover);
        }
        if matches!(stage,Document){
            return close_alias_into(&mut self.source.document,original,body,effect,reply,recover);
        }
        if recover{return Err(close_changed());}
        let turn=match stage {
            CaptureMetadataFailure=>self.transfer_capture_metadata_failure(effect),
            CaptureMetadata=>self.capture_metadata.cancel_unstarted(self.candidate.capture_receiver_mut(),effect),
            SealAnchor=>self.anchor_sources.as_mut().ok_or_else(close_changed)?.begin_close(effect),
            AnchorMetadata=>WorksheetAnchorCommitSources::retire(&mut self.anchor_sources,effect),
            SealCommit=>self.begin_commit_close(effect),
            CommitMetadata=>self.finish_commit_close(effect),
            WorksheetProof=>self.retire_binding(effect),
            DiffWitness=>self.retire_source(effect),
            RootWitness=>self.retire_root(effect),
            AnchorCandidate|AnchorAlias|Candidate|CommitAlias|Document|Complete=>return Err(close_changed()),
        };
        Ok(reply.complete(turn.result.map(|progress|if self.terminal_is_empty() {
            RetainedCloneStep::Complete(progress.unwrap_or_default())
        }else{RetainedCloneStep::Progress(progress.unwrap_or_default())}).map_err(Into::into)))
    }

    fn issued_root_shape(&self,diff:RetainedCloneRef<'_,XlsxDiff>)->Result<Option<RootShape>,ValueError>{
        let Some(root)=self.root.as_ref() else{return Ok(None)};
        if root.source!=diff.reference_identity(){return Err(close_changed());}
        Ok(Some(root.shape))
    }

    fn require_root_effect(&self,diff:RetainedCloneRef<'_,XlsxDiff>,effect:&RetainedAllocationEffect<'_>)->Result<RootShape,ValueError>{
        let shape=self.issued_root_shape(diff)?.ok_or_else(close_changed)?;
        if self.root.as_ref().map(|root|root.issuer)!=effect.work_source_turn().map(|turn|turn.issuer()){return Err(close_changed());}
        Ok(shape)
    }

    fn root_preflight_quote(&self,diff:RetainedCloneRef<'_,XlsxDiff>,original:RetainedCloneRef<'_,XlsxSnapshot>,post:RetainedCloneRef<'_,XlsxSnapshot>,body:usize,maximum:u64)->Result<(RetirementDemand,u64),ValueError>{
        Ok(match self.issued_root_shape(diff)?{
            Some(RootShape::Empty|RootShape::Other|RootShape::WorksheetAppendCandidate)=>(RetirementDemand{depth:1,..Default::default()},1),
            Some(RootShape::WorkbookCandidate)=>match self.workbook.0.get(){
                None=>(self.workbook.0.birth_demand()?,self.workbook.0.birth_work_demand()),
                Some(owner)=>owner.preflight_quote(diff,original,post,body,maximum,&self.capture_metadata,&self.capture_rejection)?,
            },
            Some(RootShape::ContentTypeEdit)=>self.opc_edit.preflight_quote(body,maximum),
            Some(RootShape::RelationshipEdit)=>self.relationships.preflight_quote(body,maximum),
            Some(RootShape::RelationshipOwnerInsertion)=>self.relationship_owner_insertion.preflight_quote(body,maximum),
            Some(RootShape::RelationshipOwnerRemoval)=>self.relationship_owner.preflight_quote(body,maximum),
            Some(RootShape::WorksheetCandidate)|None=>{
                let (_,demand,work)=self.worksheet_preflight_quote(original,diff,body,maximum)?;
                (demand,work)
            }
        })
    }

    fn workbook_commit(&self)->Result<&WorkbookPhysicalCommit,ValueError>{self.workbook.0.get().ok_or_else(close_changed)}
    fn workbook_commit_mut(&mut self)->Result<&mut WorkbookPhysicalCommit,ValueError>{self.workbook.0.get_mut().ok_or_else(close_changed)}
    fn workbook_selected(&self)->bool{self.root.as_ref().is_some_and(|root|root.shape==RootShape::WorkbookCandidate)}

    fn root_commit_quote(&self,diff:RetainedCloneRef<'_,XlsxDiff>,post:&XlsxSnapshot,body:usize)->Result<(RetirementDemand,u64),ValueError>{
        match self.issued_root_shape(diff)?{
            Some(RootShape::Empty)=>Ok((RetirementDemand{depth:1,..Default::default()},1)),
            Some(RootShape::ContentTypeEdit)=>self.opc_edit.commit_quote(diff,post),
            Some(RootShape::RelationshipEdit)=>self.relationships.commit_quote(diff),
            Some(RootShape::RelationshipOwnerInsertion)=>self.relationship_owner_insertion.commit_quote(diff,post,body,u64::MAX),
            Some(RootShape::RelationshipOwnerRemoval)=>Ok(self.relationship_owner.commit_quote()),
            Some(RootShape::WorkbookCandidate)=>self.workbook_commit()?.commit_quote(diff,body,u64::MAX),
            Some(RootShape::WorksheetAppendCandidate)=>Err(close_changed()),
            Some(RootShape::WorksheetCandidate|RootShape::Other)|None=>self.worksheet_commit_quote(diff,body,u64::MAX),
        }
    }

    fn root_commit_control(&self)->Result<(bool,bool),ValueError>{
        if self.workbook_selected(){return self.workbook_commit()?.commit_control();}
        if self.compound_selected()&&!self.anchor.applied(){return self.anchor.control(false);}
        self.candidate.physical_commit_control()
    }

    fn root_close_quote(&self,body:usize)->Result<WorksheetSourceCloseQuote,ValueError>{
        if self.workbook.release_selected(){
            return Ok(WorksheetSourceCloseQuote::local(self.workbook.0.release_demand(Some(&WorkbookBacking::release_proof()))?,1));
        }
        if let Some(workbook)=self.workbook.0.get(){
            let view=workbook.candidate_view(&self.capture_metadata,&self.capture_rejection);
            if view.close_selected().is_none(){return Ok(WorksheetSourceCloseQuote::local(WorkbookPhysicalCommit::begin_close_demand(),1));}
            let quote=view.close_native_quote(body)?;
            return Ok(WorksheetSourceCloseQuote{demand:quote.demand,work:quote.work,original_birth:quote.original_birth,original_control:quote.original_control});
        }
        if !self.opc_edit.empty(){return Ok(WorksheetSourceCloseQuote::local(self.opc_edit.close_demand()?,1));}
        if !self.relationships.empty(){return Ok(WorksheetSourceCloseQuote::local(self.relationships.close_demand()?,1));}
        if !self.relationship_owner.empty(){return Ok(WorksheetSourceCloseQuote::local(self.relationship_owner.close_demand()?,1));}
        if !self.relationship_owner_insertion.empty(){
            let owner=&self.relationship_owner_insertion;
            let(demand,work)=owner.close_quote(body)?;
            return Ok(WorksheetSourceCloseQuote{demand,work,original_birth:owner.requires_original_birth(),original_control:owner.requires_original_control()});
        }
        self.source_close_quote(body)
    }

    /// ✅ Reports complete original-source and root closure.
    pub fn terminal_is_empty(&self)->bool{self.root.is_none()&&self.workbook.0.terminal_is_empty()&&self.opc_edit.empty()&&self.relationships.empty()&&self.relationship_owner.empty()&&self.relationship_owner_insertion.empty()&&self.capture_metadata.terminal_is_empty()&&self.capture_rejection.terminal_is_empty()&&self.anchor.terminal_is_empty()&&self.anchor_sources.is_none()&&self.candidate.terminal_is_empty()&&self.commit.terminal_is_empty()&&self.path.is_none()&&self.name.is_none()&&self.lookup.is_none()&&self.binding.is_none()&&self.source.terminal_is_empty()}
}

// BEGIN_CENTRAL_WORKSHEET_APPLY
impl protocol::RetainedDiff<XlsxSnapshot> for XlsxDiff{
    type Apply=XlsxRootPreflight;
}

impl protocol::RetainedDiffApply<XlsxSnapshot,XlsxDiff> for XlsxRootPreflight{
    fn new()->Self{Self::default()}

    fn preflight_demand(&self,diff:RetainedCloneRef<'_,XlsxDiff>,original:RetainedCloneRef<'_,XlsxSnapshot>,post:RetainedCloneRef<'_,XlsxSnapshot>,body:usize,maximum:u64)->Result<RetirementDemand,ValueError>{
        let(demand,work)=self.root_preflight_quote(diff,original,post,body,maximum)?;
        Ok(demand)
    }

    fn preflight_work_demand(&self,diff:RetainedCloneRef<'_,XlsxDiff>,original:RetainedCloneRef<'_,XlsxSnapshot>,post:RetainedCloneRef<'_,XlsxSnapshot>,body:usize,maximum:u64)->Result<u64,ValueError>{
        let (_, work) = self.root_preflight_quote(diff,original,post,body,maximum)?;
        Ok(if work<=maximum{work}else{0})
    }

    fn preflight_reply<'r>(&mut self,diff:RetainedCloneRef<'_,XlsxDiff>,original:RetainedCloneRef<'_,XlsxSnapshot>,post:RetainedCloneRef<'_,XlsxSnapshot>,body:usize,maximum:u64,effect:&mut RetainedAllocationEffect<'_>,receiving:&mut semio_framework_value::native_decoding::NativeDecodeControl<'_>,reply:RetainedReply<'r,RetainedDiffPreflightAdvance>,recover:bool)->Result<RetainedDone<'r,RetainedDiffPreflightAdvance>,ValueError>{
        let Some(shape)=self.issued_root_shape(diff)? else{
            return self.worksheet_preflight_into(original,diff,body,maximum,effect,receiving,reply,recover);
        };
        self.require_root_effect(diff,effect)?;
        match shape{
            RootShape::WorksheetCandidate=>self.worksheet_preflight_into(original,diff,body,maximum,effect,receiving,reply,recover),
            RootShape::WorkbookCandidate=>match self.workbook.0.get_mut(){
                Some(owner)=>owner.preflight_into(diff,original,post,body,maximum,effect,receiving,reply,recover,&mut self.capture_metadata,&mut self.capture_rejection),
                None if !recover=>self.workbook.birth_into(body,maximum,effect,reply),
                None=>Err(close_changed()),
            },
            _ if recover=>Err(close_changed()),
            RootShape::ContentTypeEdit=>Ok(reply.complete(self.opc_edit.preflight(diff,original,post,body,maximum,effect).map_err(Into::into))),
            RootShape::RelationshipEdit=>Ok(reply.complete(self.relationships.preflight(diff,original,post,body,maximum,effect).map_err(Into::into))),
            RootShape::RelationshipOwnerInsertion=>Ok(reply.complete(self.relationship_owner_insertion.preflight(diff,original,post,body,maximum,effect).map_err(Into::into))),
            RootShape::RelationshipOwnerRemoval=>Ok(reply.complete(self.relationship_owner.preflight(diff,original,post,body,maximum,effect).map_err(Into::into))),
            RootShape::Empty|RootShape::Other|RootShape::WorksheetAppendCandidate=>{
                let status=if maximum>0&&effect.performed(1)?{RetainedDiffPreflightAdvance::Ready(Default::default(),shape==RootShape::Empty)}
                    else{RetainedDiffPreflightAdvance::Progress(Default::default())};
                Ok(reply.complete(Ok(status)))
            }
        }
    }

    fn preflight_control_demand(&self,diff:RetainedCloneRef<'_,XlsxDiff>,original:RetainedCloneRef<'_,XlsxSnapshot>,body:usize,maximum:u64)->Result<Option<(RetirementDemand,u64)>,ValueError>{
        match self.issued_root_shape(diff)?{
            Some(RootShape::WorkbookCandidate)=>return self.workbook.0.get().map_or(Ok(None),|owner|owner.preflight_control_demand(diff,body,maximum,&self.capture_metadata,&self.capture_rejection)),
            Some(RootShape::WorksheetCandidate)=>{},
            _=>return Ok(None),
        }
        let(stage,demand,work)=self.worksheet_preflight_quote(original,diff,body,maximum)?;
        use WorksheetCaptureReceiveStage::{Acknowledgement,Metadata,Semantic};
        Ok(match stage{
            WorksheetPreflightStage::Receive(Semantic|Acknowledgement)=>Some((demand,work)),
            WorksheetPreflightStage::Receive(Metadata(_)) if self.capture_metadata.control_selected()?=>Some((demand,work)),
            WorksheetPreflightStage::CaptureRejection if self.capture_rejection.control_selected(&self.capture_metadata)?=>Some((demand,work)),
            WorksheetPreflightStage::CaptureDrain if self.candidate.capture_drain_control()?.0=>Some((demand,work)),
            _=>None,
        })
    }

    fn advance_preflight_control(&mut self,diff:RetainedCloneRef<'_,XlsxDiff>,original:RetainedCloneRef<'_,XlsxSnapshot>,body:usize,maximum:u64,receiving:&mut semio_framework_value::native_decoding::NativeDecodeControl<'_>)->Result<(),ValueError>{
        use WorksheetCaptureReceiveStage::{Acknowledgement,Metadata,Semantic};
        if receiving.original_work_source_turn()?.map(|turn|turn.issuer())!=self.root.as_ref().map(|root|root.issuer){return Err(close_changed());}
        if self.issued_root_shape(diff)?==Some(RootShape::WorkbookCandidate){
            return self.workbook.0.get_mut().ok_or_else(close_changed)?.advance_preflight_control(diff,body,maximum,receiving,&mut self.capture_metadata,&mut self.capture_rejection);
        }
        self.verify_candidate_diff(diff)?;
        let(stage,demand,_)=self.worksheet_preflight_quote(original,diff,body,maximum)?;
        match stage{
            WorksheetPreflightStage::CaptureDrain=>{
                if !self.candidate.capture_drain_control()?.0{return Err(close_changed())}
                let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:demand.copy_bytes,maximum_capacity_bytes:demand.capacity_bytes,maximum_release_bytes:demand.release_bytes,maximum_depth:demand.depth};
                let poll=receiving.with_retirement::<_,ValueError>(grant,|retirement|retirement.with_original_close(|loan|Ok(self.candidate.capture_drain_birth(loan,grant))))?;
                if let RetainedWorkPoll::Complete(turn)=poll{turn.result.map_err(|error|error.into_value_error())?;}
            }
            WorksheetPreflightStage::Receive(Semantic|Acknowledgement)=>{self.capture_receiver_control(diff,receiving)?;}
            WorksheetPreflightStage::Receive(Metadata(operation))=>{
                let turn=self.capture_metadata.advance_control(operation,self.candidate.capture_receiver_mut(),receiving)?;
                if turn.status==WorksheetMetadataDriveStatus::Refused{return Err(close_changed().with_retained_progress(turn.progress))}
            }
            WorksheetPreflightStage::CaptureRejection=>{
                self.capture_rejection.advance_control(&mut self.capture_metadata,self.candidate.capture_receiver_mut(),receiving)?;
            }
            _=>return Err(close_changed()),
        }
        Ok(())
    }

    fn pending_preflight_close_demand(&self)->Option<RetirementDemand>{
        if self.workbook_selected(){return self.workbook.0.get()?.pending_preflight_close_demand(&self.capture_metadata,&self.capture_rejection)}
        use WorksheetMetadataCancelStage::{Control,Local};
        if self.capture_metadata.failure_transfer_quote().ok().flatten().is_some(){return None}
        let selected=if self.capture_rejection_selected(){
            self.capture_rejection_frontier().ok().map(|(demand,_)|demand)
        }else{
            match self.capture_metadata.cancel_recovery_stage().ok()?{
                Local=>self.capture_metadata.cancel_recovery_quote().ok().flatten().map(|(demand,_)|demand),
                Control=>self.capture_metadata.cancel_recovery_native_demand().ok().flatten(),
                _=>self.candidate_parts_ref()?.1.capture_receiver().pending_close_native_demand(),
            }
        };
        selected.map(|demand|RetirementDemand{depth:demand.depth.max(1),..demand})
    }

    fn recover_preflight_close(&mut self,control:&mut semio_framework_value_native_decoding_loan::NativeRetirementDecodeControl<'_, '_>)->Result<RetainedCloneProgress,ValueError>{
        if self.workbook_selected(){
            let issuer=self.root.as_ref().ok_or_else(close_changed)?.issuer;
            if control.original_work_source_turn()?.map(|turn|turn.issuer())!=Some(issuer){return Err(close_changed());}
            return self.workbook.0.get_mut().ok_or_else(close_changed)?.recover_preflight_close(control,&mut self.capture_metadata,&mut self.capture_rejection);
        }
        use WorksheetMetadataCancelStage::{Control,Local};
        if self.capture_rejection_selected(){return self.recover_capture_rejection(control);}
        match self.capture_metadata.cancel_recovery_stage()?{
            Local=>{
                let(demand,work)=self.capture_metadata.cancel_recovery_quote()?.ok_or_else(close_changed)?;
                let receiver=self.candidate.capture_receiver_mut();
                let metadata=&mut self.capture_metadata;
                match control.with_original_effect_retirement_reported(demand,work,|control,effect|metadata.cancel_recovery_local_retirement(receiver,control,effect))?{
                    Some((turn,_))=>Ok(turn?.progress),
                    None=>Ok(Default::default()),
                }
            }
            Control=>Ok(self.capture_metadata.cancel_recovery_retirement(self.candidate.capture_receiver_mut(),control)?.progress),
            _=>{
                let(sources,candidate)=self.candidate_parts().ok_or_else(close_changed)?;
                candidate.capture_receiver_mut().recover_close_native(sources,control)?;
                Ok(Default::default())
            }
        }
    }

    fn take_messages(&mut self)->Vec<protocol::MutationMessage>{Vec::new()}

    fn commit_demand(&self,diff:RetainedCloneRef<'_,XlsxDiff>,_:RetainedCloneRef<'_,XlsxSnapshot>,post:&XlsxSnapshot,body:usize)->Result<RetirementDemand,ValueError>{
        Ok(self.root_commit_quote(diff,post,body)?.0)
    }

    fn commit_work_demand(&self,diff:RetainedCloneRef<'_,XlsxDiff>,_:RetainedCloneRef<'_,XlsxSnapshot>,post:&XlsxSnapshot,body:usize)->Result<u64,ValueError>{
        Ok(self.root_commit_quote(diff,post,body)?.1)
    }

    fn commit(&mut self,_:RetainedCloneRef<'_,XlsxDiff>,_:RetainedCloneRef<'_,XlsxSnapshot>,_:&mut XlsxSnapshot,_:&mut RetainedAllocationEffect<'_>,_:protocol::ApplyCapability)->semio_framework_value::OriginalRetirementOutcome{
        RetainedWorkOutcome{result:Err(ValueError::invariant("XLSX commit requires its original reply").into()),work:0}
    }

    fn commit_requires_reply(&self)->bool{true}

    fn commit_reply<'r>(&mut self,diff:RetainedCloneRef<'_,XlsxDiff>,original:RetainedCloneRef<'_,XlsxSnapshot>,post:&mut XlsxSnapshot,body:usize,maximum:u64,effect:&mut RetainedAllocationEffect<'_>,capability:protocol::ApplyCapability,reply:RetainedReply<'r>,recover:bool)->Result<RetainedDone<'r>,ValueError>{
        let shape=self.require_root_effect(diff,effect)?;
        match shape {
            RootShape::RelationshipOwnerInsertion=>self.relationship_owner_insertion.commit_into(diff,original,post,body,maximum,effect,capability,reply,recover),
            RootShape::WorkbookCandidate=>self.workbook_commit_mut()?.commit_into(diff,original,post,body,maximum,effect,reply,recover,None),
            RootShape::WorksheetAppendCandidate=>Err(close_changed()),
            RootShape::WorksheetCandidate|RootShape::Other=>self.worksheet_commit_into(diff,original,post,body,maximum,effect,capability,reply,recover,None),
            _ if recover=>Err(close_changed()),
            RootShape::ContentTypeEdit=>Ok(reply.complete(self.opc_edit.commit(diff,original,post,maximum,effect).map_err(Into::into))),
            RootShape::RelationshipEdit=>Ok(reply.complete(self.relationships.commit(diff,original,post,maximum,effect).map_err(Into::into))),
            RootShape::RelationshipOwnerRemoval=>Ok(reply.complete(self.relationship_owner.commit(diff,original,post,maximum,effect,capability).map_err(Into::into))),
            RootShape::Empty=>{
                let step=if maximum>0&&effect.performed(1)?{RetainedCloneStep::Complete(Default::default())}else{RetainedCloneStep::Progress(Default::default())};
                Ok(reply.complete(Ok(step)))
            }
        }
    }

    fn commit_requires_original_birth(&self)->bool{self.root_commit_control().is_ok_and(|(birth,_)|birth)}
    fn commit_requires_original_control(&self)->bool{self.root_commit_control().is_ok_and(|(_,control)|control)}

    fn commit_original_birth_step(&mut self,original:&mut OriginalRetirementCloseLoan<'_>,grant:RetainedCloneGrant)->OriginalRetirementPoll{
        if self.workbook_selected(){
            return match self.workbook_commit_mut(){
                Ok(workbook)=>workbook.commit_original_birth(original,grant),
                Err(error)=>RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(error.into()),work:0}),
            };
        }
        if self.compound_selected()&&!self.anchor.applied(){return self.anchor.close_original_birth(original,grant,false);}
        self.candidate.physical_commit_original_birth(original,grant)
    }

    fn commit_original_reply<'r>(&mut self,diff:RetainedCloneRef<'_,XlsxDiff>,original:RetainedCloneRef<'_,XlsxSnapshot>,post:&mut XlsxSnapshot,loan:&mut OriginalRetirementCloseLoan<'_>,body:usize,maximum:u64,effect:&mut RetainedAllocationEffect<'_>,capability:protocol::ApplyCapability,reply:RetainedReply<'r>,recover:bool)->Result<RetainedDone<'r>,ValueError>{
        match self.require_root_effect(diff,effect)? {
            RootShape::WorkbookCandidate=>self.workbook_commit_mut()?.commit_into(diff,original,post,body,maximum,effect,reply,recover,Some(loan)),
            RootShape::WorksheetAppendCandidate=>Err(close_changed()),
            _=>self.worksheet_commit_into(diff,original,post,body,maximum,effect,capability,reply,recover,Some(loan)),
        }
    }

    fn commit_post_demand(&self)->Option<(RetirementDemand,u64)>{self.opc_edit.post_demand().or_else(||self.relationships.post_demand()).or_else(||self.relationship_owner.post_demand()).or_else(||self.relationship_owner_insertion.post_demand()).or_else(||self.candidate.commit_post_demand()).or_else(||self.workbook.0.get().and_then(WorkbookPhysicalCommit::commit_post_quote))}
    fn commit_post_pending(&self)->bool{self.opc_edit.post_pending()||self.relationships.post_pending()||self.relationship_owner.post_pending()||self.relationship_owner_insertion.post_pending()||self.candidate.commit_post_pending()||self.workbook.0.get().is_some_and(WorkbookPhysicalCommit::post_pending)}

    fn acknowledge_commit_post(&mut self,diff:RetainedCloneRef<'_,XlsxDiff>,original:RetainedCloneRef<'_,XlsxSnapshot>,post:&mut XlsxSnapshot,proof:&semio_framework_value::native_decoding::OriginalConstructionPostProof<'_>,effect:&mut RetainedAllocationEffect<'_>,recover:bool)->Result<RetainedCloneProgress,ValueError>{
        match self.require_root_effect(diff,effect)? {
            RootShape::ContentTypeEdit=>self.opc_edit.acknowledge(diff,original,post,proof,effect,recover),
            RootShape::RelationshipEdit=>self.relationships.acknowledge(diff,original,post,proof,effect,recover),
            RootShape::RelationshipOwnerInsertion=>self.relationship_owner_insertion.acknowledge(diff,original,post,proof,effect,recover),
            RootShape::RelationshipOwnerRemoval=>self.relationship_owner.acknowledge(diff,original,post,proof,effect,recover),
            RootShape::WorksheetCandidate=>self.acknowledge_worksheet_commit_post(diff,original,post,proof,effect,recover).result.map(Option::unwrap_or_default),
            RootShape::WorkbookCandidate=>self.workbook_commit_mut()?.acknowledge_post(original,post,proof,effect,recover).result.map(Option::unwrap_or_default),
            RootShape::Empty|RootShape::Other|RootShape::WorksheetAppendCandidate=>Err(close_changed()),
        }
    }

    fn begin_close(&mut self){}
    fn close_demand(&self,body:usize)->Result<RetirementDemand,ValueError>{Ok(self.root_close_quote(body)?.demand)}
    fn close_work_demand(&self,body:usize)->Result<u64,ValueError>{Ok(self.root_close_quote(body)?.work)}
    fn requires_original_birth(&self)->bool{if !self.relationship_owner_insertion.empty(){return self.relationship_owner_insertion.requires_original_birth();}self.root_close_quote(usize::MAX).is_ok_and(|quote|quote.original_birth)}
    fn requires_original_control(&self)->bool{if !self.relationship_owner_insertion.empty(){return self.relationship_owner_insertion.requires_original_control();}self.root_close_quote(usize::MAX).is_ok_and(|quote|quote.original_control)}

    fn close_original_birth_demand(&self,body:usize)->Result<RetirementDemand,ValueError>{
        let quote=self.root_close_quote(body)?;
        if quote.original_birth{Ok(quote.demand)}else{Err(close_changed())}
    }

    fn close_original_birth_step(&mut self,original:&mut OriginalRetirementCloseLoan<'_>,grant:RetainedCloneGrant)->OriginalRetirementPoll{
        if let Some(workbook)=self.workbook.0.get_mut(){
            let binding=original.original_work().binding_identity();
            if self.root.as_ref().is_some_and(|root|binding.is_ok_and(|binding|binding.source_turn().map(|turn|turn.issuer())==Some(root.issuer))){
                return workbook.candidate_drive(&mut self.capture_metadata,&mut self.capture_rejection).close_native_birth(original,grant);
            }
            return RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(close_changed().into()),work:0});
        }
        if self.relationship_owner_insertion.requires_original_birth(){return self.relationship_owner_insertion.close_original_birth_step(original,grant);}
        self.close_sources_birth(original,grant)
    }

    fn close_reply<'r>(&mut self,original:Option<&mut OriginalRetirementCloseLoan<'_>>,body:usize,effect:&mut RetainedAllocationEffect<'_>,reply:RetainedReply<'r>,recover:bool)->Result<RetainedDone<'r>,ValueError>{
        if self.workbook.release_selected(){
            let issuer=self.root.as_ref().ok_or_else(close_changed)?.issuer;
            if recover||!self.workbook_selected()||effect.work_source_turn().map(|turn|turn.issuer())!=Some(issuer){return Err(close_changed());}
            return self.workbook.0.release_retirement_into(Some(WorkbookBacking::release_proof()),effect,reply.progress());
        }
        if let Some(workbook)=self.workbook.0.get_mut(){
            let issuer=self.root.as_ref().ok_or_else(close_changed)?.issuer;
            if effect.work_source_turn().map(|turn|turn.issuer())!=Some(issuer){return Err(close_changed());}
            if workbook.close_stage().is_none(){
                if recover{return Err(close_changed());}
                let turn=workbook.begin_close(effect);
                return Ok(reply.complete(turn.result.map(|progress|RetainedCloneStep::Progress(progress.unwrap_or_default())).map_err(Into::into)));
            }
            return workbook.candidate_drive(&mut self.capture_metadata,&mut self.capture_rejection).close_native_into(original,body,u64::MAX,effect,reply.progress(),recover);
        }
        let package_owners=(!self.opc_edit.empty(),!self.relationships.empty(),!self.relationship_owner.empty(),!self.relationship_owner_insertion.empty());
        if package_owners==(false,false,false,false){return self.close_sources_into(original,body,u64::MAX,effect,reply,recover);}
        let issuer=self.root.as_ref().ok_or_else(close_changed)?.issuer;
        if effect.work_source_turn().map(|turn|turn.issuer())!=Some(issuer){return Err(close_changed());}
        let result=match package_owners{
            (false,false,false,true)=>return self.relationship_owner_insertion.close_into(original,body,effect,reply,recover),
            _ if recover=>return Err(close_changed()),
            (true,_,_,_)=>self.opc_edit.close(effect),
            (_,true,_,_)=>self.relationships.close(effect),
            (_,_,true,_)=>self.relationship_owner.close(effect),
            _=>return Err(close_changed()),
        };
        Ok(reply.complete(result.map_err(Into::into)))
    }

    fn terminal_is_empty(&self)->bool{Self::terminal_is_empty(self)}
}
// END_CENTRAL_WORKSHEET_APPLY
impl XlsxRootPreflight{
    /// 📦 Quotes the retained items of the selected root preflight turn.
    pub fn preflight_item_demand(&self,diff:RetainedCloneRef<'_,XlsxDiff>,original:RetainedCloneRef<'_,XlsxSnapshot>,post:RetainedCloneRef<'_,XlsxSnapshot>,body:usize,maximum:u64)->Result<usize,ValueError>{
        let (_,work)=self.root_preflight_quote(diff,original,post,body,maximum)?;if work==0||work>maximum{return Ok(0)}
        match self.issued_root_shape(diff)?{
            Some(RootShape::WorkbookCandidate)=>match self.workbook.0.get(){Some(owner)=>owner.preflight_item_demand(diff,original,post,body,maximum,&self.capture_metadata,&self.capture_rejection),None=>Ok(1)},
            Some(RootShape::WorksheetCandidate)|None=>match self.worksheet_preflight_quote(original,diff,body,maximum)?.0{WorksheetPreflightStage::Indexed=>self.candidate_parts_ref().ok_or_else(close_changed)?.1.indexed_preparation_item_demand(),_=>Ok(1)},
            _=>Ok(1),
        }
    }
}

}

}
// END_RETAINED_PARTS
pub use semio_s_artifact_stdio_xlsx_base_worksheet_edit::sparse_diff_frontier as retained_source;
pub use retained_parts::retained_root;

pub use semio_s_artifact_stdio_xlsx_base_worksheet_edit::authored_insertion as worksheet_insertion;
pub use semio_s_artifact_stdio_xlsx_base_worksheet_edit::sparse_diff_source;

impl worksheet_insertion::WorksheetPatchStorage for XlsxDiff {
    fn worksheet_modification_path(&self, index: usize) -> Option<&str> {
        Some(&self.xml_parts.as_ref()?.modified.get(index)?.id)
    }

    fn worksheet_modification_document(&self, index: usize) -> Option<&XmlDiff> {
        let patch = &self.xml_parts.as_ref()?.modified.get(index)?.patch;
        if patch.content_type.is_some() { return None; }
        patch.document.as_ref()
    }
}

//#region 🔖️XmlPartDiffTypes
/// 🩹 The sparse patch of one XML part: its content type and its document diff.
#[derive(Clone, Debug, Default, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase")]
pub struct XlsxXmlPartDiff {
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub content_type: Option<String>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub document: Option<XmlDiff>,
}

semio_s_artifact_stdio_contract::stdio_list_delta! {
    /// 🪡️ The positional delta of the XML parts, keyed by part name.
    pub XlsxXmlPartsDelta { removal: XlsxXmlPartRemoval, insertion: XlsxXmlPartInsertion, relocation: XlsxXmlPartRelocation, modification: XlsxXmlPartModification, row: XlsxXmlPart, patch: XlsxXmlPartDiff, list: Vec<XlsxXmlPart>, keyed: String }
}
//#endregion 🔖️XmlPartDiffTypes

//#region 🔖️Diff
/// 🔺️ Diff for `stdio.xlsx`.
/// Every keyed collection (content-type entries, OPC parts, relationships by owner, XML parts) is a positional list delta of the kernel (`protocol::list_delta`):
/// `removed`/`inserted`/`moved` rows with base/after coordinates and `modified` rows with sparse typed patches -- never a whole `order` key list.
#[derive(Clone, Debug, Default, PartialEq, value_derive::ToValue, value_derive::FromValue, ArtifactSchema, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase")]
#[artifact_schema(id = "s.stdio.xlsx.diff")]
pub struct XlsxDiff {
    #[state(artifact)]
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub opc: Option<OpcDiff>,
    #[state(artifact)]
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub xml_parts: Option<XlsxXmlPartsDelta>,
}
//#endregion 🔖️Diff

#[path = "worksheet-append-preflight.rs"]
mod worksheet_append_preflight;
#[path = "worksheet-append-driver.rs"]
mod worksheet_append_driver;
#[path = "worksheet-append-inert.rs"]
mod worksheet_append_inert;
pub use worksheet_append_driver::WorksheetAppendSourcePreflight;
#[path = "worksheet-append-source.rs"]
mod worksheet_append_source;
#[path = "worksheet-append-lanes.rs"]
mod worksheet_append_lanes;
#[path = "worksheet-append-part.rs"]
mod worksheet_append_part;
#[path = "worksheet-append-layout.rs"]
mod worksheet_append_layout;
pub use worksheet_append_layout::{WorksheetAppendPartLayout, WorksheetAppendPartLayoutPreflight};
pub use worksheet_append_lanes::{WorksheetAppendLane, WorksheetAppendProjection};
pub use worksheet_append_source::{RetainedWorksheetAppendPreflight, RetainedWorksheetAppendProof};
pub use worksheet_append_preflight::{WorksheetAppendStructuralCursor, WorksheetAppendStructuralProof};

#[path = "worksheet-append-metadata-match.rs"]
mod worksheet_append_metadata_match;
pub use worksheet_append_metadata_match::WorksheetAppendMetadataCursor;

#[path = "worksheet-insert-link.rs"]
mod worksheet_insert_link;
pub use worksheet_insert_link::WorksheetInsertLinkCursor;

#[path = "worksheet-insert-inventory.rs"]
mod worksheet_insert_inventory;
pub use worksheet_insert_inventory::{WorksheetAppendEntry, WorksheetAppendEntryCursor, WorksheetAppendLocation, WorksheetAppendLocationCursor, WorksheetAppendRoster, WorksheetAppendRosterCursor, WorksheetInsertInventory, WorksheetInsertInventoryCursor};

/// 🧩 Borrows the package lanes of a worksheet insertion before original-source validation.
pub struct WorksheetInsertShape<'a> {
    pub workbook_part: &'a str,
    pub relationship_owner: &'a str,
    pub sheets_child: usize,
    pub entry: &'a semio_s_artifact_stdio_xml::schema::diff::XmlChildAdded,
    pub metadata: &'a [semio_s_artifact_stdio_xml::schema::diff::XmlChildModified],
    pub part: &'a XlsxXmlPartInsertion,
    pub relationship: &'a semio_s_artifact_stdio_zip::opc::diff::OpcRelationshipInsertion,
    pub override_entry: &'a semio_s_artifact_stdio_zip::opc::diff::OpcContentTypeInsertion,
}

impl XlsxDiff {
    /// 📎 Identifies the four outer insertion lanes before the original-source and metadata checks.
    pub fn worksheet_insert_shape(&self) -> Option<WorksheetInsertShape<'_>> {
        use crate::standards::v_ecma_376::subsets::base::schema::vocabulary::{
            REL_TYPE_WORKSHEET, REL_TYPE_WORKSHEET_STRICT, WORKSHEET_CONTENT_TYPE,
        };
        use semio_s_artifact_stdio_xml::schema::diff::{XmlChildModified, XmlElementDiff, XmlNodeDiff};
        let (relationship_owner, relationship, override_entry) = self.opc.as_ref()?.related_part_insertions()?;
        let parts = self.xml_parts.as_ref()?;
        let ([part], [workbook], [], []) = (parts.inserted.as_slice(), parts.modified.as_slice(), parts.removed.as_slice(), parts.moved.as_slice()) else { return None };
        if workbook.patch.content_type.is_some() || part.row.content_type != WORKSHEET_CONTENT_TYPE
            || override_entry.row.content_type != WORKSHEET_CONTENT_TYPE
            || relationship.row.target_mode != OpcTargetMode::Internal
            || !matches!(relationship.row.rel_type.as_str(), REL_TYPE_WORKSHEET | REL_TYPE_WORKSHEET_STRICT)
        {
            return None;
        }
        let XmlDiff { root: Some(XmlNodeDiff::Element(root)), prolog: None, epilog: None, declaration: None, doctype: None } =
            workbook.patch.document.as_ref()? else { return None };
        let XmlElementDiff { name: None, attributes: None, children: Some(children) } = root else { return None };
        let ([XmlChildModified { index: sheets_child, diff: XmlNodeDiff::Element(sheets) }, metadata @ ..], [], []) =
            (children.modified.as_slice(), children.removed.as_slice(), children.added.as_slice()) else { return None };
        let XmlElementDiff { name: None, attributes: None, children: Some(children) } = sheets else { return None };
        let ([entry], [], []) = (children.added.as_slice(), children.removed.as_slice(), children.modified.as_slice()) else { return None };
        if !matches!(&entry.item, XmlNode::Element { .. }) { return None; }
        Some(WorksheetInsertShape {
            workbook_part: workbook.id.as_str(), relationship_owner, sheets_child: *sheets_child,
            entry, metadata, part, relationship, override_entry,
        })
    }

    /// 📄 Lends the sole changed XML document and its original part key.
    pub fn single_xml_part_document(&self) -> Option<(&str, &XmlDiff)> {
        let parts = self.xml_parts.as_ref()?;
        if self.opc.is_some() || !parts.removed.is_empty() || !parts.inserted.is_empty() || !parts.moved.is_empty() {
            return None;
        }
        let [row] = parts.modified.as_slice() else { return None };
        if row.patch.content_type.is_some() { return None; }
        Some((row.id.as_str(), row.patch.document.as_ref()?))
    }
}

impl semio_s_artifact_stdio_xlsx_base_worksheet_edit::workbook_root_authority::WorkbookPhysicalDiff for XlsxDiff {
    fn single_workbook_document(&self) -> Option<(&str, &semio_s_artifact_stdio_xml::schema::diff::XmlDiff)> {
        self.single_xml_part_document()
    }
}

impl sparse_diff_source::SparseDiffSource for XlsxDiff {
    type Modification = XlsxXmlPartModification;
    type Document = retained_parts::RetainedXmlDiff;
    fn modification(&self,index:usize)->Option<&Self::Modification>{self.xml_parts.as_ref()?.modified.get(index)}
    fn document(row:&Self::Modification)->Option<&Self::Document>{row.patch.document.as_ref()}
}

//#region 🔖️XmlPartDiffLogic
fn apply_xml_part(part: &mut XlsxXmlPart, diff: &XlsxXmlPartDiff, capability: protocol::ApplyCapability) -> MutationApplyResult<()> {
    if let Some(document) = &diff.document {
        let mut snapshot = XmlSnapshot { schema: STDIO_XML_DOCUMENT_SCHEMA.into(), doc: std::mem::take(&mut part.document) };
        let result = document.apply(&mut snapshot, capability);
        part.document = snapshot.doc;
        result?;
    }
    if let Some(content_type) = &diff.content_type {
        part.content_type.clone_from(content_type);
    }
    Ok(())
}

impl RowPatch<XlsxXmlPart> for XlsxXmlPartDiff {
    fn commit_into(&self, row: &mut XlsxXmlPart, capability: protocol::ApplyCapability) -> Result<(), MutationApplyError> {
        apply_xml_part(row, self, capability)
    }

    fn stage_from(&self, row: &XlsxXmlPart, capability: protocol::ApplyCapability) -> Result<Option<XlsxXmlPart>, MutationApplyError> {
        let document = match &self.document { Some(diff) => diff.stage_document(&row.document, capability)?, None => row.document.clone() };
        Ok(Some(XlsxXmlPart { path: row.path.clone(), content_type: self.content_type.clone().unwrap_or_else(|| row.content_type.clone()), document }))
    }

    fn absorb(&mut self, later: Self) {
        if later.content_type.is_some() {
            self.content_type = later.content_type;
        }
        self.document = match (self.document.take(), later.document) {
            (None, value) | (value, None) => value,
            (Some(mut left), Some(right)) => {
                left.absorb(right);
                Some(left)
            }
        };
    }

    fn inverse(&self, row: &XlsxXmlPart) -> Self {
        Self { content_type: self.content_type.as_ref().map(|_| row.content_type.clone()), document: self.document.as_ref().map(|document| document.inverse_document(&row.document)) }
    }

    fn is_empty(&self) -> bool {
        self.content_type.is_none() && self.document.is_none()
    }
}

/// 🔢️ `(advertised, actual)`: the `uniqueCount` a shared strings table (`sst` root) advertises and the number of `si` entries it holds; `None` for any other part and for a
/// table that advertises no readable count.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn shared_string_counts(part: &XlsxXmlPart) -> Option<(usize, usize)> {
    let root = part.document.root.as_ref()?;
    let XmlNode::Element { name, attrs, children } = root else { return None };
    let scope = namespace_scope(&[], root);
    let (namespace, local) = expanded_element_name(name, &scope).ok()?;
    if local != "sst" || ![SML_NS, SML_NS_STRICT].contains(&namespace.as_str()) {
        return None;
    }
    let advertised = attrs.iter().find(|attr| attr.name == "uniqueCount")?.value.parse::<usize>().ok()?;
    let actual = children.iter().filter(|child| element_matches(child, &namespace_scope(&scope, child), &[namespace.as_str()], "si").unwrap_or(false)).count();
    Some((advertised, actual))
}

/// 🧮️ The central applier's derived-data rule: a shared strings table whose advertised `uniqueCount` matched its entries before the diff keeps matching after it. The count is
/// never written by a leaf diff -- every kind that adds or removes an entry leaves it to this rule -- and a table that already disagreed with itself is left untouched.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn refresh_unique_count(base: &XlsxXmlPart, next: &mut XlsxXmlPart) {
    if !shared_string_counts(base).is_some_and(|(advertised, actual)| advertised == actual) { return; }
    let Some((_, actual)) = shared_string_counts(next) else { return };
    if let Some(XmlNode::Element { attrs, .. }) = next.document.root.as_mut() {
        if let Some(attr) = attrs.iter_mut().find(|attr| attr.name == "uniqueCount") {
            attr.value = actual.to_string();
        }
    }
}
//#endregion 🔖️XmlPartDiffLogic

//#region 🔖️Apply
impl MutationDiff<XlsxSnapshot> for XlsxDiff {}

impl semio_s_artifact_stdio_zip_opc_retained::relationship_preflight::OpcRelationshipPreflightSource for XlsxDiff {
    type Base = XlsxSnapshot;

    fn relationship_diff(&self) -> Option<&OpcDiff> {
        if self.xml_parts.is_some() { return None; }
        self.opc.as_ref()
    }

    fn relationship_owners(base: &XlsxSnapshot) -> &semio_s_artifact_stdio_zip::opc::OpcRelationshipOwners {
        &base.opc.relationships
    }
}

impl semio_s_artifact_stdio_zip_opc_retained::relationship_apply::OpcRelationshipApplySource for XlsxDiff {
    fn relationship_owners_mut(base: &mut XlsxSnapshot) -> &mut semio_s_artifact_stdio_zip::opc::OpcRelationshipOwners {
        &mut base.opc.relationships
    }
}

impl OpcContentTypePreflightSource for XlsxDiff {
    type Base = XlsxSnapshot;

    fn content_type_diff(&self) -> Option<&OpcDiff> {
        if self.xml_parts.is_some() { return None; }
        self.opc.as_ref()
    }

    fn content_types(base: &XlsxSnapshot) -> &OpcContentTypes {
        &base.opc.content_types
    }

    fn content_types_mut(base: &mut XlsxSnapshot) -> &mut OpcContentTypes {
        &mut base.opc.content_types
    }
}

enum OpcChange<'a> {
    ContentType(OpcContentTypeChange),
    Relationships(OpcRelationshipChange<'a>),
    RelatedPart(OpcRelatedPartChange<'a>),
    RelationshipOwners(semio_s_artifact_stdio_zip::opc::OpcRelationshipOwners),
    Package(OpcPackage),
}

impl OpcChange<'_> {
    fn swap(&mut self, opc: &mut OpcPackage) -> MutationApplyResult<()> {
        match self {
            Self::ContentType(change) => change.swap(&mut opc.content_types),
            Self::Relationships(change) => return change.swap(opc).map_err(|error| error.under(["opc"])),
            Self::RelatedPart(change) => return change.swap(opc).map_err(|error| error.under(["opc"])),
            Self::RelationshipOwners(owners) => std::mem::swap(owners, &mut opc.relationships),
            Self::Package(package) => std::mem::swap(package, opc),
        }
        Ok(())
    }
}

enum XmlPartChange {
    Insert(XlsxXmlPartInsertion),
    Remove(usize),
}

impl XmlPartChange {
    fn apply(self, parts: &mut Vec<XlsxXmlPart>) -> Self {
        match self {
            Self::Insert(addition) => {
                parts.insert(addition.index, addition.row);
                Self::Remove(addition.index)
            }
            Self::Remove(index) => Self::Insert(XlsxXmlPartInsertion { index, row: parts.remove(index) }),
        }
    }
}

fn stage_related_xml_parts(
    diff: &XlsxDiff,
    base: &Vec<XlsxXmlPart>,
    capability: protocol::ApplyCapability,
) -> MutationApplyResult<Option<(XmlPartChange, Vec<(usize, XlsxXmlPart)>)>> {
    let Some(parts) = &diff.xml_parts else { return Ok(None); };
    let ([workbook], []) = (parts.modified.as_slice(), parts.moved.as_slice()) else { return Ok(None); };
    let change = match (parts.inserted.as_slice(), parts.removed.as_slice()) {
        ([addition], []) if diff.worksheet_insert_shape().is_some()
            && addition.index <= base.len()
            && workbook.id != addition.row.path
            && !base.iter().any(|part| part.path == addition.row.path) => XmlPartChange::Insert(addition.clone()),
        ([], [removal]) if workbook.patch.content_type.is_none()
            && workbook.patch.document.is_some()
            && workbook.id != removal.id
            && base.get(removal.index).is_some_and(|part| part.path == removal.id
                && part.content_type == crate::standards::v_ecma_376::subsets::base::schema::vocabulary::WORKSHEET_CONTENT_TYPE)
            && diff.opc.as_ref().and_then(OpcDiff::related_part_removals).is_some_and(|(owner, _, content_type)| {
                owner == workbook.id && content_type.id.strip_prefix('/') == Some(removal.id.as_str())
            }) => XmlPartChange::Remove(removal.index),
        _ => return Ok(None),
    };
    let modification = XlsxXmlPartsDelta::modification(workbook.id.clone(), workbook.patch.clone());
    let Some(rows) = modification.stage_modifications(base, capability)? else { return Ok(None); };
    Ok(Some((change, rows)))
}

impl protocol::ColdMutationDiff<XlsxSnapshot> for XlsxDiff {
    fn absorb(&mut self, other: Self) {
        self.opc = match (self.opc.take(), other.opc) {
            (None, value) | (value, None) => value,
            (Some(mut left), Some(right)) => {
                left.absorb(right);
                Some(left)
            }
        };
        self.xml_parts = compose_optional(self.xml_parts.take(), other.xml_parts);
    }

    fn apply(&self, unpublished: &mut XlsxSnapshot, capability: protocol::ApplyCapability) -> MutationApplyResult<()> {
        let mut opc = self.opc.as_ref().map(|diff| {
            let under_opc = |error: MutationApplyError| error.under(["opc"]);
            if let Some(change) = diff.stage_single_content_type_edit(&unpublished.opc.content_types, capability).map_err(under_opc)? {
                return Ok(OpcChange::ContentType(change));
            }
            if let Some(change) = diff.stage_existing_relationship_edit(&unpublished.opc, capability).map_err(under_opc)? {
                return Ok(OpcChange::Relationships(change));
            }
            if let Some(change) = diff.stage_related_part_change(&unpublished.opc, capability).map_err(under_opc)? {
                return Ok(OpcChange::RelatedPart(change));
            }
            if let Some(owners) = diff.stage_relationship_owners(&unpublished.opc, capability).map_err(under_opc)? {
                return Ok(OpcChange::RelationshipOwners(owners));
            }
            let mut next = unpublished.opc.clone();
            diff.commit_into(&mut next, capability).map_err(under_opc)?;
            Ok::<_, MutationApplyError>(OpcChange::Package(next))
        }).transpose()?;
        let (parts, mut sparse, xml_part_change) = if let Some(diff) = &self.xml_parts {
            let apply = |error: MutationApplyError| error.under(["xmlParts"]);
            if let Some((change, rows)) = stage_related_xml_parts(self, &unpublished.xml_parts, capability).map_err(apply)? {
                if matches!(change, XmlPartChange::Insert(_)) {
                    unpublished.xml_parts.try_reserve(1).map_err(|error| {
                        apply(MutationApplyError::new("mutation.apply.capacity", error.to_string()))
                    })?;
                }
                (None, rows, Some(change))
            } else if let Some(rows) = diff.stage_modifications(&unpublished.xml_parts, capability).map_err(apply)? {
                (None, rows, None)
            } else {
                let mut next = diff.commit_onto(&unpublished.xml_parts, capability).map_err(apply)?;
                for change in &diff.modified {
                    if let (Some(base), Some(part)) = (unpublished.xml_parts.iter().find(|p| p.path == change.id), next.iter_mut().find(|p| p.path == change.id)) { refresh_unique_count(base, part); }
                }
                (Some(next), Vec::new(), None)
            }
        } else { (None, Vec::new(), None) };
        if let Some(opc) = &mut opc { opc.swap(&mut unpublished.opc)?; }
        for (index, part) in &mut sparse { refresh_unique_count(&unpublished.xml_parts[*index], part); std::mem::swap(&mut unpublished.xml_parts[*index], part); }
        let rollback = xml_part_change.map(|change| change.apply(&mut unpublished.xml_parts));
        let previous_parts = parts.map(|next| std::mem::replace(&mut unpublished.xml_parts, next));
        if let Err(error) = unpublished.validate_authority() {
            if let Some(opc) = &mut opc { opc.swap(&mut unpublished.opc)?; }
            if let Some(change) = rollback { change.apply(&mut unpublished.xml_parts); }
            if let Some(parts) = previous_parts { unpublished.xml_parts = parts; }
            for (index, part) in &mut sparse { std::mem::swap(&mut unpublished.xml_parts[*index], part); }
            return Err(MutationApplyError::new("mutation.apply.invalid-snapshot", error.to_string()));
        }
        Ok(())
    }
}
//#endregion 🔖️Apply

//#region 🔖️DiffAlgebra
impl DiffAlgebra<XlsxSnapshot> for XlsxDiff {
    fn is_empty(&self) -> bool {
        self.opc.is_none() && self.xml_parts.is_none()
    }
}

impl protocol::ColdDiffAlgebra<XlsxSnapshot> for XlsxDiff {
    fn inverse(&self, base: &XlsxSnapshot) -> Self {
        XlsxDiff { opc: self.opc.as_ref().map(|d| d.rewind(&base.opc)), xml_parts: self.xml_parts.as_ref().map(|diff| diff.inverse(&base.xml_parts)) }
    }
}
//#endregion 🔖️DiffAlgebra

//#region 🔖️HandcraftedDiffCodec
/// 🧪️ F6: **hand-rolled** `protocol::DiffCodec` for `XlsxDiff` — required per the doc comment on
/// `XlsxDiff` itself (real `cargo check` failure: `XlsxCellValue: DslField` not satisfied, plus the
/// generic positional list delta type has no `DslField` impl either). Same grammar
/// style `GifDiff`/`SvgDiff`'s hand-rolled codecs use (bracket-depth-aware split, hex for
/// strings/bytes, `[0]`/`[1,x]` for `Option<T>`, `[removed];[modified];[added]` for collection
/// triples) — see `f6-recon-report.md` §5 for the primitive rationale; this file re-derives its own
/// copies of the small helper functions since each hand-rolled codec is self-contained (no shared
/// "hand-roll helpers" module exists yet). One addition beyond the gif/svg precedent: a GENERIC
/// `enc_triple`/`dec_triple` pair, since the positional list delta is reused across the canonical
/// content-type, binary-part, relationship-list, relationship-owner, and XML-part collections — writing near-identical
/// bespoke encoders would violate this ticket's "concise code" rule for no benefit.
//#region 🔖️Primitives

//#endregion 🔖️Primitives

//#region 🔖️CellValueCodec

//#endregion 🔖️CellValueCodec

//#region 🔖️WorkbookCodec

//#endregion 🔖️WorkbookCodec

//#region 🔖️BinaryCodecs
/// 🧪️ FG-wave: real recursive BINARY twins of every text-form codec above, backing the upgraded
/// `DiffBinary::encode_diff`/`decode_diff` below (and, via re-export, `../🧬️mutations/🦀️.rs`'s
/// own upgraded `OpBinary`) — replaces F6's `print_diff().into_bytes()` text-as-binary shortcut.
/// Real LEB128-varint-framed length-prefixed strings/bytes (`store::pack_rt::write_varint_u64` +
/// `store::ByteReader`), 1-byte tri-state presence tags, and 1-byte enum-variant tags — genuinely
/// structured binary, never hex-ASCII text reused as "binary". Same shape docx's own
/// `🔺️diff/🦀️.rs` `BinaryPrimitives`/`ValueBinaryCodecs`/`GenericTripleBinaryCodecs`/
/// `DiffValueBinaryCodecs` regions establish (this wave's OPC pattern-setter); duplicated here
/// (not imported) per this repo's per-artifact hand-roll convention (no shared "hand-roll
/// helpers" module exists yet, see this file's own `HandcraftedDiffCodec` doc comment).
//#region 🔖️BinaryPrimitives

//#endregion 🔖️BinaryPrimitives

//#region 🔖️ValueBinaryCodecs

//#endregion 🔖️ValueBinaryCodecs
//#endregion 🔖️BinaryCodecs

//#region 🔖️TopLevel

//#endregion 🔖️TopLevel

//#region 🔖️DemoCases
/// 🧪️ The demo cases proper, built declaratively: `default()` (empty diff) and an archive comment edit.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn demo_diff_cases() -> Vec<XlsxDiff> {
    vec![XlsxDiff::default(), XlsxDiff { opc: Some(OpcDiff { comment: Some("archive comment".into()), ..Default::default() }), xml_parts: None }]
}
//#endregion 🔖️DemoCases
//#endregion 🔖️HandcraftedDiffCodec

//#region 🧪️Tests
//#endregion 🧪️Tests
