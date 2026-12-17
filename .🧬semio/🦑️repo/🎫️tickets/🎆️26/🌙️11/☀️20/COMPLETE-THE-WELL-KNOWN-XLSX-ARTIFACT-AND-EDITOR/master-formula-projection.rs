//! 🌿 Projects a shared master formula from the authenticated worksheet root.
use super::{StoreCellSource,shared_master_directory::Master};
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneProgress,RetainedWorkOutcome,ValueError,retained_clone::{RetainedCloneRef,retained_clone_grant_admits}};
use semio_s_artifact_stdio_xlsx_base_inferences::standards::v_ecma_376::subsets::base::schema::inferences::cell_address::XlsxCellAddress;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSnapshot;
use semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;

/// 🌿 Projects a formula only from the same Store-issued worksheet root.
/// The master coordinate must be supplied by an independently authenticated directory witness.
pub(super) fn project_master_formula<'a>(
    target:&StoreCellSource,snapshot:RetainedCloneRef<'_,XlsxSnapshot>,address:RetainedCloneRef<'_,XlsxCellAddress>,
    root:RetainedCloneRef<'a,XmlNode>,master:Master,effect:&mut RetainedAllocationEffect<'_>,
)->RetainedWorkOutcome<Option<(RetainedCloneRef<'a,XmlNode>,RetainedCloneProgress)>>{
    let before=effect.performed_work();
    let result=(||{
        if effect.invocation().is_none()||effect.work_source_turn().is_none(){return Err(fault())}
        let quote=RetainedCloneRef::<XmlNode>::projection_work_demand(4)?;
        let total=quote.checked_add(4).ok_or_else(fault)?;
        let demand=RetainedCloneRef::<XmlNode>::projection_demand::<XmlNode>();
        if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<total{return Ok(None)}
        if !effect.performed(4)?{return Err(fault())}
        target.position_in(snapshot,address).ok_or_else(fault)?;
        if target.reborrow_root(snapshot,address)?.reference_identity()!=root.reference_identity(){return Err(fault())}
        let path=master.cell.path;
        let projected=root.project_paid(master.formula_child,4,quote,effect.grant(),move |root|{
            let mut work=0u128;
            let result=(||{
                let mut node=root;
                for index in [path[0],path[1],path[2],master.formula_child] {
                    work+=1;
                    let XmlNode::Element{children,..}=node else{return Err(fault())};
                    node=children.get(index).ok_or_else(fault)?;
                }
                if !matches!(node,XmlNode::Element{..}){return Err(fault())}
                Ok(node)
            })();
            RetainedWorkOutcome{result,work}
        });
        let paid=u64::try_from(projected.work).map_err(|_|fault())?;
        if !effect.performed(paid)?{return Err(fault())}
        projected.result
    })();
    RetainedWorkOutcome{result,work:effect.performed_work()-before}
}
fn fault()->ValueError{ValueError::invariant("shared master formula changed its original worksheet source")}
