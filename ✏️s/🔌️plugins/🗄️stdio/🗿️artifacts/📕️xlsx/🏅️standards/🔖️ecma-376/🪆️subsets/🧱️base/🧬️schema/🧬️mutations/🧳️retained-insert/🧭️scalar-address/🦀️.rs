//! 🧭️ Fixed-shape original address binding for a proved scalar vacancy.

use super::{ScalarInsertionSite, ScalarVacancyProof, xlsx_inferences::cell_address::XlsxCellVacancyAddress, xlsx_model::vocabulary::revision::WorksheetChildInsertion};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetirementDemand, ValueError, retained_clone::{OriginalSourceTurnIssuerIdentity, RetainedCloneRef, retained_clone_grant_admits}};
use semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;
use std::mem::size_of;

/// 🪪️ Holds the exact issued worksheet and address identities, but not a revision authority proof.
#[derive(Clone, Copy)]
pub struct ScalarAddressBinding { source: (u64, usize, usize, usize), address: (u64, usize, usize, usize), site: ScalarInsertionSite, unanchor: Option<usize> }

impl ScalarAddressBinding {
    /// 📏️ Quotes fixed shape validation and binding publication.
    pub fn receive_demand() -> RetirementDemand { RetirementDemand { copy_bytes: size_of::<Option<Self>>() + size_of::<ScalarInsertionSite>(), depth: 1, ..Default::default() } }
    /// ⛽️ Quotes the fixed source, coordinate, placement and path-shape checks.
    pub fn receive_work() -> u64 { 8 }
    /// 🧭️ Binds a completed vacancy to the same original coordinate and canonical sheetData path.
    pub fn receive(proof: &ScalarVacancyProof, source: RetainedCloneRef<'_, XmlNode>, address: RetainedCloneRef<'_, XlsxCellVacancyAddress>, output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        if output.is_some() { return Err(ValueError::invariant("scalar address binding slot is occupied")); }
        let demand = Self::receive_demand();
        if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < Self::receive_work() { return Ok(RetainedCloneStep::Progress(Default::default())); }
        if !effect.performed(Self::receive_work())? { return Err(ValueError::invariant("scalar address binding exceeded Work")); }
        let receipt = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() };
        let site = proof.verified_site(source).map_err(|error| ValueError::invariant(error).with_retained_progress(receipt))?;
        let sheet_data = match site.insertion { WorksheetChildInsertion::Row { sheet_data, .. } | WorksheetChildInsertion::Cell { sheet_data, .. } => sheet_data };
        let address_value = address.get();
        let index = match site.insertion { WorksheetChildInsertion::Row { row, .. } => row, WorksheetChildInsertion::Cell { cell, .. } => cell };
        let placement_matches = address_value.placement.as_ref().is_none_or(|placement| !placement.unanchor_next && placement.index == index);
        if (address_value.row, address_value.column) != proof.target() || !placement_matches || address_value.worksheet.node_path.as_slice() != [sheet_data] {
            return Err(ValueError::invariant("scalar insertion address shape differs from its vacancy").with_retained_progress(receipt));
        }
        *output = Some(Self { source: source.reference_identity(), address: address.reference_identity(), site, unanchor: None });
        Ok(RetainedCloneStep::Complete(receipt))
    }

    /// 🧷 Binds an unanchor only after its complete same-source successor proof.
    pub fn receive_with_unanchor(proof:&ScalarVacancyProof, unanchor:&ScalarUnanchorProof, source:RetainedCloneRef<'_,XmlNode>, address:RetainedCloneRef<'_,XlsxCellVacancyAddress>, output:&mut Option<Self>, effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,ValueError>{
        if output.is_some(){return Err(unanchor_fault());}let q=Self::receive_demand();if !retained_clone_grant_admits(effect.grant(),q)||effect.remaining_work_units()?<Self::receive_work(){return Ok(RetainedCloneStep::Progress(Default::default()));}if !effect.performed(Self::receive_work())?{return Err(unanchor_fault());}let mark=unanchor_receipt(q);
        unanchor.check(proof,source,address,effect).map_err(|e|e.with_retained_progress(mark))?;let successor=unanchor.successor(proof,source,address).ok_or_else(||unanchor_fault().with_retained_progress(mark))?;let site=proof.verified_site(source).map_err(|e|ValueError::invariant(e).with_retained_progress(mark))?;
        *output=Some(Self{source:source.reference_identity(),address:address.reference_identity(),site,unanchor:Some(successor)});Ok(RetainedCloneStep::Complete(mark))
    }

    /// 📍 Reports the proved unanchor only for the exact bound sources.
    pub fn unanchor_successor(&self,source:RetainedCloneRef<'_,XmlNode>,address:RetainedCloneRef<'_,XlsxCellVacancyAddress>)->Option<usize>{self.site(source,address)?;self.unanchor}

    /// 📍️ Reborrows the bound site only while both exact original issued references remain live.
    pub fn site(&self, source: RetainedCloneRef<'_, XmlNode>, address: RetainedCloneRef<'_, XlsxCellVacancyAddress>) -> Option<ScalarInsertionSite> {
        (self.source == source.reference_identity() && self.address == address.reference_identity()).then_some(self.site)
    }
}

/// 🚦 Reports bounded successor scanning or the exact original sibling index.
pub enum ScalarUnanchorProgress { Progress(RetainedCloneProgress), NeedWork(usize), Ready(RetainedCloneProgress, usize) }

/// 🧷 Proves that an authored insertion can remove exactly one successor anchor.
pub struct ScalarUnanchorProof {
    source: (u64,usize,usize,usize), address: (u64,usize,usize,usize), issuer: OriginalSourceTurnIssuerIdentity,
    site: ScalarInsertionSite, cursor: super::xlsx_inferences::cell_address::worksheet_cells::WorksheetCellCursor,
    expected: super::xlsx_model::vocabulary::array_anchor_lexemes::ArrayAnchorCoordinates, successor: Option<usize>,
}
impl ScalarUnanchorProof {
    /// 📏 Quotes fixed source binding and retirement.
    pub fn custody_demand()->RetirementDemand { RetirementDemand { copy_bytes:size_of::<Option<Self>>(),depth:1,..Default::default() } }
    /// 📥 Selects only an authored unanchor placement matching a completed original vacancy.
    pub fn receive(proof:&ScalarVacancyProof,source:RetainedCloneRef<'_,XmlNode>,address:RetainedCloneRef<'_,XlsxCellVacancyAddress>,output:&mut Option<Self>,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,ValueError>{
        if output.is_some(){return Err(unanchor_fault());}let q=Self::custody_demand();if !retained_clone_grant_admits(effect.grant(),q)||effect.remaining_work_units()?<64{return Ok(RetainedCloneStep::Progress(Default::default()));}if !effect.performed(64)?{return Err(unanchor_fault());}let mark=unanchor_receipt(q);
        let site=proof.verified_site(source).map_err(|e|ValueError::invariant(e).with_retained_progress(mark))?;let a=address.get();
        let WorksheetChildInsertion::Cell{sheet_data,cell,..}=site.insertion else{return Err(unanchor_fault().with_retained_progress(mark));};
        let placement=a.placement.as_ref().filter(|p|p.unanchor_next && p.index==cell).ok_or_else(||unanchor_fault().with_retained_progress(mark))?;let _=placement;
        if (a.row,a.column)!=proof.target()||a.worksheet.node_path.as_slice()!=[sheet_data]{return Err(unanchor_fault().with_retained_progress(mark));}
        let column=a.column.checked_add(1).ok_or_else(||unanchor_fault().with_retained_progress(mark))?;
        let expected=super::xlsx_model::vocabulary::array_anchor_lexemes::ArrayAnchorCoordinates::new(a.row,column,a.row,column).map_err(|e|ValueError::invariant(e).with_retained_progress(mark))?;
        let issuer=effect.work_source_turn().map(|t|t.issuer()).ok_or_else(||unanchor_fault().with_retained_progress(mark))?;
        *output=Some(Self{source:source.reference_identity(),address:address.reference_identity(),issuer,site,cursor:Default::default(),expected,successor:None});Ok(RetainedCloneStep::Complete(mark))
    }
    /// 📏 Quotes one fixed-state cursor turn with bounded input work.
    pub fn next_demand(&self,maximum:usize)->Result<(RetirementDemand,u64),ValueError>{if self.successor.is_some(){return Ok((RetirementDemand::default(),0));}let n=maximum.min(128);Ok((RetirementDemand{copy_bytes:size_of::<Self>(),depth:1,..Default::default()},u64::try_from(n).map_err(|_|unanchor_fault())?))}
    /// ⏭ Finds the first following real cell and verifies its exact final anchor.
    pub fn advance(&mut self,proof:&ScalarVacancyProof,source:RetainedCloneRef<'_,XmlNode>,address:RetainedCloneRef<'_,XlsxCellVacancyAddress>,maximum:usize,effect:&mut RetainedAllocationEffect<'_>)->semio_framework_value::RetainedWorkOutcome<ScalarUnanchorProgress>{
        let before=effect.performed_work();let result=(||{self.check(proof,source,address,effect)?;if let Some(index)=self.successor{return Ok(ScalarUnanchorProgress::Ready(Default::default(),index));}if maximum<18{return Ok(ScalarUnanchorProgress::NeedWork(18));}let(q,w)=self.next_demand(maximum)?;if !retained_clone_grant_admits(effect.grant(),q)||effect.remaining_work_units()?<w{return Ok(ScalarUnanchorProgress::Progress(Default::default()));}if !effect.performed(16)?{return Err(unanchor_fault());}let mark=unanchor_receipt(q);
            let budget=maximum.min(128)-16;let (used,status)=match self.cursor.advance(source.get(),budget){Ok(value)=>value,Err(e)=>{let _=effect.performed(budget as u64)?;return Err(ValueError::invariant(e).with_retained_progress(mark));}};if used>budget||!effect.performed(used as u64)?{return Err(unanchor_fault().with_retained_progress(mark));}
            use super::xlsx_inferences::cell_address::worksheet_cells::WorksheetCellStatus;
            match status {
                WorksheetCellStatus::Cell(cell)=>{let WorksheetChildInsertion::Cell{sheet_data,row,cell:at}=self.site.insertion else{return Err(unanchor_fault().with_retained_progress(mark));};
                    if cell.path[0]==sheet_data && cell.path[1]==row && cell.path[2]>=at {
                        if !cell.explicit || cell.row!=address.get().row || cell.col!=address.get().column+1{return Err(unanchor_fault().with_retained_progress(mark));}
                        let root=source.get();
                        let sheet=unanchor_child(root,cell.path[0]).ok_or_else(||unanchor_fault().with_retained_progress(mark))?;let row_node=unanchor_child(sheet,cell.path[1]).ok_or_else(||unanchor_fault().with_retained_progress(mark))?;let node=unanchor_child(row_node,cell.path[2]).ok_or_else(||unanchor_fault().with_retained_progress(mark))?;
                        let XmlNode::Element{attrs,..}=node else{return Err(unanchor_fault().with_retained_progress(mark));};let attr=attrs.last().ok_or_else(||unanchor_fault().with_retained_progress(mark))?;
                        if attr.name!="r" || attr.value!=self.expected.reference(){return Err(unanchor_fault().with_retained_progress(mark));}self.successor=Some(cell.path[2]);return Ok(ScalarUnanchorProgress::Ready(mark,cell.path[2]));
                    }
                }
                WorksheetCellStatus::Complete=>return Err(unanchor_fault().with_retained_progress(mark)),_=>{}
            }
            Ok(ScalarUnanchorProgress::Progress(mark))
        })();semio_framework_value::RetainedWorkOutcome{result,work:effect.performed_work()-before}
    }
    /// 🔒 Returns the proved original successor only for the same vacancy and issued sources.
    pub fn successor(&self,proof:&ScalarVacancyProof,source:RetainedCloneRef<'_,XmlNode>,address:RetainedCloneRef<'_,XlsxCellVacancyAddress>)->Option<usize>{if self.source!=source.reference_identity()||self.address!=address.reference_identity()||proof.verified_site(source).ok()!=Some(self.site){return None;}self.successor}
    /// ♻ Returns fixed cursor state under the original Source issuer.
    pub fn retire(output:&mut Option<Self>,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,ValueError>{let Some(owner)=output.as_ref()else{return Ok(RetainedCloneStep::Complete(Default::default()));};let q=Self::custody_demand();if !retained_clone_grant_admits(effect.grant(),q)||effect.remaining_work_units()?<1{return Ok(RetainedCloneStep::Progress(Default::default()));}if !effect.performed(1)?{return Err(unanchor_fault());}let mark=unanchor_receipt(q);if effect.work_source_turn().map(|t|t.issuer())!=Some(owner.issuer){return Err(unanchor_fault().with_retained_progress(mark));}*output=None;Ok(RetainedCloneStep::Complete(mark))}
    fn check(&self,proof:&ScalarVacancyProof,source:RetainedCloneRef<'_,XmlNode>,address:RetainedCloneRef<'_,XlsxCellVacancyAddress>,effect:&RetainedAllocationEffect<'_>)->Result<(),ValueError>{if self.source!=source.reference_identity()||self.address!=address.reference_identity()||effect.work_source_turn().map(|t|t.issuer())!=Some(self.issuer)||proof.verified_site(source).ok()!=Some(self.site){return Err(unanchor_fault());}Ok(())}
}
fn unanchor_receipt(q:RetirementDemand)->RetainedCloneProgress{RetainedCloneProgress{copied_items:1,copied_bytes:q.copy_bytes,..Default::default()}}
fn unanchor_fault()->ValueError{ValueError::invariant("successor unanchor does not match the original vacancy") }

fn unanchor_child(node:&XmlNode,index:usize)->Option<&XmlNode>{match node{XmlNode::Element{children,..}=>children.get(index),_=>None}}
