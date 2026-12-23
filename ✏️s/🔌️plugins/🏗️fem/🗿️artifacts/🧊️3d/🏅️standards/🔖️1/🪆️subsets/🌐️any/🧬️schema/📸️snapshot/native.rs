//! 🛬️ Original authoring owners receive persistent FEM rows through physical grants and retain every close frontier.
use super::{Fem3dSnapshot, Fem3dSnapshotValue, FemIdentityKind};
use semio_framework_value::{
    OriginalRetirementCloseLoan, OriginalRetirementPoll, RetainedAllocationEffect, RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, ValueError, ValueRefusalKind,
    retained_clone::{RetainedCloneClose, RetainedCloneGrant, RetainedCloneProgress, RetainedCloneSource, RetainedCloneStep, StagedSourceAdmission, retained_clone_grant_admits},
    retirement::{RetireOwned, RetirementCursor, RetirementStep},
};
use semio_framework_value_native_owned::native_decoding::{NativeDecodeControl, OriginalConstructionAuthority, owned::{NativeReceiveSlot, native_work_limit}};
use semio_framework_value_persistent::list::persistent::PersistentList;
use semio_framework_value::shared_issuance::SealedShared;
use semio_s_fem_receiving::reply::{admission_advance, admission_demand, OriginalStepRecipient, receiving_failure, settled};
use semio_s_fem_material::volumetric::{FemMaterial, FemMaterialValue};
use semio_s_fem_node::volumetric::{FemNode, FemNodeValue};
use std::mem::{ManuallyDrop, size_of};
type Nodes = SealedShared<PersistentList<FemNode>>;
type Materials = SealedShared<PersistentList<FemMaterial>>;
type NodeReceiver = NativeReceiveSlot<Vec<FemNodeValue>, Nodes>;
type MaterialReceiver = NativeReceiveSlot<Vec<FemMaterialValue>, Materials>;
const ACTION_WORK: u64 = 4;
/// 🪢️ A synchronous recipient never leaves a child pending, so a pending poll is a typed refusal instead of a loop.
fn settle<T, E: From<ValueError>>(poll: RetainedWorkPoll<T, E>) -> RetainedWorkOutcome<T, E> {
    match poll {
        RetainedWorkPoll::Complete(turn) => turn,
        RetainedWorkPoll::Pending { work } => RetainedWorkOutcome { result: Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "FEM receiving child cannot stay pending on a synchronous recipient").into()), work },
    }
}
/// 🔁️ A pending child keeps its state and is polled again on the next transition instead of being refused.
fn retry<E>(poll: RetainedWorkPoll<RetainedCloneStep, E>) -> RetainedWorkOutcome<RetainedCloneStep, E> {
    match poll {
        RetainedWorkPoll::Complete(turn) => turn,
        RetainedWorkPoll::Pending { work } => RetainedWorkOutcome { result: Ok(RetainedCloneStep::Progress(Default::default())), work },
    }
}
fn invalid() -> ValueError {
    ValueError::literal(ValueRefusalKind::InvariantViolated, "FEM receiving requires its original source and funded phase")
}
fn fixed(bytes: usize) -> RetirementDemand {
    RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() }
}
fn receipt(d: RetirementDemand) -> RetainedCloneProgress {
    RetainedCloneProgress { copied_items: 1, copied_bytes: d.copy_bytes, retained_capacity_bytes: d.capacity_bytes, released_bytes: d.release_bytes }
}



impl Fem3dSnapshot {
    /// 🫴️ Receives an already admitted authoring owner inside the original snapshot wallet and retirement publication frame.
    pub fn receive_authoring(value:&mut Option<Fem3dSnapshotValue>,output:&mut Option<Self>,owner:&mut store::NativeSnapshotDecodeOwner<'_,'_>)->RetainedWorkOutcome<(),store::NativeSnapshotFailure>{
        owner.receive_nested::<Fem3dReceiving,Self,store::NativeSnapshotFailure>(output,&mut |slot,output,birth,birth_unwind,original|store::native_snapshot_turn(|work|{
            work.take(validate_authoring(value.as_ref().ok_or_else(invalid)?,original))?;
            let g=original.remaining_grant();let d=Fem3dReceiving::birth_demand();
            if !retained_clone_grant_admits(g,d){return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit,"original FEM snapshot wallet cannot capture its authoring owner").into())}
            let demand=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes,maximum_depth:d.depth};
            let turn=original.effect(demand,birth,birth_unwind,&mut |performed,physical|{let born=Fem3dReceiving::empty(g);let actual=born.work;let(rx,p)=born.result?;*slot=Some(rx);*performed=true;*physical=p;if actual!=1{return Err(invalid())}Ok(())});work.take(turn)?;birth.reset_completed()?;
            let turn=original.move_existing(value,&mut slot.as_mut().ok_or_else(invalid)?.pending,birth,birth_unwind);work.take(turn)?;birth.reset_completed()?;
            work.take(original.drive_cursor(slot,output,&mut |rx,output,_,_,native,body|{
                let g=body.remaining_grant();
                if rx.ready(){
                    let turn=rx.take(g);
                    RetainedWorkOutcome{work:turn.work,result:turn.result.and_then(|out|out.map_or(Ok(()),|(value,p)|{*output=Some(value);body.record_progress(p)})).map_err(store::NativeSnapshotFailure::from)}
                }else if native.has_construction_recipient(){
                    let turn=rx.advance(native,g.maximum_copy_bytes,g);
                    RetainedWorkOutcome{work:turn.work,result:turn.result.and_then(|step|body.record_progress(step.progress()).map_err(store::NativeSnapshotFailure::from))}
                }else{
                    let mut recipient=OriginalConstructionAuthority::new(OriginalStepRecipient::new(g));
                    let mut work=0;
                    let result=match recipient.with_loan(&mut (),|loan|native.with_construction_recipient(loan,|native|{let turn=rx.advance(native,g.maximum_copy_bytes,g);work=turn.work;turn.result})){Ok(result)=>result,Err(error)=>Err(error.into())};
                    RetainedWorkOutcome{work,result:result.and_then(|step|body.record_progress(step.progress()).map_err(store::NativeSnapshotFailure::from))}
                }
            }))
        }))
    }

}

impl Default for Fem3dSnapshot {
    fn default() -> Self {
        Self::from_reference(Default::default()).expect("an empty FEM snapshot seals")
    }
}

impl Fem3dSnapshot {
    /// ❄️ Reference projection copies the persistent rows into the explicit authoring value for cold algebra and reports.
    pub fn to_reference(&self) -> Fem3dSnapshotValue {
        Fem3dSnapshotValue {
            nodes: self.nodes.iter().map(|n| FemNodeValue { id: n.id.to_string(), x: n.x, y: n.y, z: n.z }).collect(),
            elements: self.elements.clone(),
            materials: self.materials.iter().map(|m| FemMaterialValue { id: m.id.to_string(), name: m.name.to_string(), e: m.e, g: m.g, nu: m.nu, rho: m.rho, alpha: m.alpha }).collect(),
            sections: self.sections.clone(),
            solids: self.solids.clone(),
            supports: self.supports.clone(),
            load_cases: self.load_cases.clone(),
            combinations: self.combinations.clone(),
            analysis: self.analysis.clone(),
            mesh: self.mesh.clone(),
        }
    }
    /// ❄️ Constructs a persistent snapshot from validated, explicitly owned authoring rows.
    pub fn from_reference(value: Fem3dSnapshotValue) -> Result<Self, ValueError> {
        use super::cold as cold;
        validate_cold_authoring(&value)?;
        let Fem3dSnapshotValue { nodes, materials, elements, solids, sections, supports, load_cases, combinations, analysis, mesh } = value;
        let nodes = cold::nodes(nodes)?;
        let materials = match cold::materials(materials) { Ok(materials)=>materials, Err(error)=>{if cold::discard_nodes(nodes).is_err(){unreachable!("unpublished cold node pages have no aliases")}return Err(error)} };
        Ok(Self { nodes, materials, elements, solids, sections, supports, load_cases, combinations, analysis, mesh })
    }
}

/// 🧲️ Persistent snapshots decode from wire values through the explicit authoring rows and retire a decoded-but-unused owner through the funded protocol.
impl semio_framework_value::FromValue for Fem3dSnapshot {
    fn from_value(value: semio_framework_value::DslValue) -> Result<Self, ValueError> {
        Self::from_reference(<Fem3dSnapshotValue as semio_framework_value::FromValue>::from_value(value)?)
    }
    fn retire_decoded(self) {
        semio_s_fem_receiving::cold::retire(self);
    }
}

fn validate_cold_authoring(value: &Fem3dSnapshotValue) -> Result<(), ValueError> {
    use std::collections::HashSet;
    use crate::standards::v1::subsets::any::schema::structure::{FemElement,FemLoad,element_id};
    let invalid = || ValueError::literal(ValueRefusalKind::InvalidValue, "FEM reference graph or row is invalid");
    value.validate_interaction_identities()?;
    for n in value.nodes.iter() { if !(n.x.is_finite() && n.y.is_finite() && n.z.is_finite()) { return Err(invalid()); } }
    for m in value.materials.iter() { if !(m.e.is_finite() && m.e > 0.0 && m.nu.is_finite() && m.nu > -1.0 && m.nu < 0.5 && m.rho.is_finite() && m.rho > 0.0 && m.g.is_finite() && m.g > 0.0 && (0.0..=semio_s_fem_material::MAXIMUM_ALPHA).contains(&m.alpha)) { return Err(invalid()); } }
    let nodes: HashSet<&str> = value.nodes.iter().map(|v|v.id.as_str()).collect();
    let materials: HashSet<&str> = value.materials.iter().map(|v|v.id.as_str()).collect();
    let sections: HashSet<&str> = value.sections.iter().map(|v|v.id.as_str()).collect();
    let elements: HashSet<&str> = value.elements.iter().map(element_id).collect();
    let solids: HashSet<&str> = value.solids.iter().map(|v|v.id.as_str()).collect();
    
    for element in &value.elements {
        let (start,end,material,section) = match element { FemElement::Bar { start,end,material_id,section_id,.. } | FemElement::Frame { start,end,material_id,section_id,.. } => (start,end,material_id,section_id) };
        if !(nodes.contains(start.as_str()) && nodes.contains(end.as_str()) && materials.contains(material.as_str()) && sections.contains(section.as_str())) { return Err(invalid()); }
    }
    for support in &value.supports {
        let target = if support.face.is_none() { nodes.contains(support.node_id.as_str()) } else { solids.contains(support.face.solid_id.as_str()) };
        if !(target && support.violation().is_none()) { return Err(invalid()); }
    }
    for case in &value.load_cases { for load in &case.loads {
        let target = match load {
            FemLoad::Nodal {node_id,..} | FemLoad::Prescribed {node_id,..} => nodes.contains(node_id.as_str()),
            FemLoad::MemberUdl {element_id,..} | FemLoad::MemberThermal {element_id,..} => elements.contains(element_id.as_str()),
            FemLoad::Area {solid_id,..} | FemLoad::Face {solid_id,..} | FemLoad::Point {solid_id,..} | FemLoad::Thermal {solid_id,..} => solids.contains(solid_id.as_str()),
        };
        if !(target && load.violation().is_none()) { return Err(invalid()); }
    }}
    Ok(())
}

fn validate_authoring(value:&Fem3dSnapshotValue,owner:&mut store::NativeSnapshotDecodeOwner<'_,'_>)->RetainedWorkOutcome<(),store::NativeSnapshotFailure>{
    let mut completed=None;
    owner.receive_nested::<super::FemIdentityIndex,(),store::NativeSnapshotFailure>(&mut completed,&mut |slot,completed,progress,unwind,original|store::native_snapshot_turn(|meter|{
        meter.take(super::FemIdentityIndex::receive(value,slot,original))?;let index=slot.as_ref().unwrap();
        for element in &value.elements{
            let(start,end,material,section)=semio_s_fem_receiving::inspect(original,progress,unwind,meter,||Ok(match element{
                crate::standards::v1::subsets::any::schema::structure::FemElement::Bar{start,end,material_id,section_id,..}|crate::standards::v1::subsets::any::schema::structure::FemElement::Frame{start,end,material_id,section_id,..}=>(start.as_str(),end.as_str(),material_id.as_str(),section_id.as_str())
            }))?;
            index.probe_rank(value,FemIdentityKind::Node,start,original,progress,unwind,meter)?;
            index.probe_rank(value,FemIdentityKind::Node,end,original,progress,unwind,meter)?;
            index.probe_rank(value,FemIdentityKind::Material,material,original,progress,unwind,meter)?;
            index.probe_rank(value,FemIdentityKind::Section,section,original,progress,unwind,meter)?;
        }
        for support in &value.supports {
            let (kind, target) = semio_s_fem_receiving::inspect(original, progress, unwind, meter, || Ok(if support.face.is_none() { (FemIdentityKind::Node, support.node_id.as_str()) } else { (FemIdentityKind::Solid, support.face.solid_id.as_str()) }))?;
            index.probe_rank(value, kind, target, original, progress, unwind, meter)?;
            semio_s_fem_receiving::inspect(original, progress, unwind, meter, || if support.violation().is_none() { Ok(()) } else { Err(ValueError::literal(ValueRefusalKind::InvalidValue, "FEM support is inadmissible")) })?;
        }
        for case in &value.load_cases{
            let loads=semio_s_fem_receiving::inspect(original,progress,unwind,meter,||Ok(case.loads.as_slice()))?;
            for load in loads{
                use crate::standards::v1::subsets::any::schema::structure::FemLoad;
                let(kind,id)=semio_s_fem_receiving::inspect(original,progress,unwind,meter,||Ok(match load{
                    FemLoad::Nodal{node_id,..}|FemLoad::Prescribed{node_id,..}=>(FemIdentityKind::Node,node_id.as_str()),
                    FemLoad::MemberUdl{element_id,..}|FemLoad::MemberThermal{element_id,..}=>(FemIdentityKind::Element,element_id.as_str()),
                    FemLoad::Area{solid_id,..}|FemLoad::Face{solid_id,..}|FemLoad::Point{solid_id,..}|FemLoad::Thermal{solid_id,..}=>(FemIdentityKind::Solid,solid_id.as_str()),
                }))?;
                index.probe_rank(value,kind,id,original,progress,unwind,meter)?;
                semio_s_fem_receiving::inspect(original,progress,unwind,meter,||if load.violation().is_none(){Ok(())}else{Err(ValueError::literal(ValueRefusalKind::InvalidValue,"FEM load values are inadmissible"))})?;
            }
        }
        *completed=Some(());Ok(())
    }))
}
/// 🧳️ Every partial list, source alias and untransferred snapshot stays in this owner until explicitly closed.
pub struct Fem3dReceiving {
    pending: ManuallyDrop<Option<Fem3dSnapshotValue>>,
    admission: ManuallyDrop<Option<StagedSourceAdmission<Fem3dSnapshotValue, Fem3dSnapshotValue>>>,
    source: ManuallyDrop<Option<RetainedCloneSource<Fem3dSnapshotValue>>>,
    nodes_receiver: ManuallyDrop<Option<NodeReceiver>>,
    materials_receiver: ManuallyDrop<Option<MaterialReceiver>>,
    nodes: ManuallyDrop<Option<Nodes>>,
    materials: ManuallyDrop<Option<Materials>>,
    output: ManuallyDrop<Option<Fem3dSnapshot>>,
    retirement: RetainedCloneClose,
    validated: usize,
    phase: u8,
    closing: bool,
}
impl Fem3dReceiving {
    /// 📏️ Quotes only the freshly initialized receiving header.
    pub fn birth_demand()->RetirementDemand{fixed(size_of::<Self>())}
    /// 🪑️ Initializes an empty receiver only when its exact header is admitted.
    pub fn empty(g:RetainedCloneGrant)->RetainedWorkOutcome<(Self,RetainedCloneProgress),ValueError>{
        let d=Self::birth_demand();if !retained_clone_grant_admits(g,d){return RetainedWorkOutcome{result:Err(ValueError::literal(ValueRefusalKind::OwnershipLimit,"FEM receiving header exceeds its admitted grant")),work:0}}
        RetainedWorkOutcome{result:Ok((
            Self {
                pending: ManuallyDrop::new(None),
                admission: ManuallyDrop::new(None),
                source: ManuallyDrop::new(None),
                nodes_receiver: ManuallyDrop::new(None),
                materials_receiver: ManuallyDrop::new(None),
                nodes: ManuallyDrop::new(None),
                materials: ManuallyDrop::new(None),
                output: ManuallyDrop::new(None),
                retirement: Default::default(),
                validated: 0,
                phase: 0,
                closing: false,
            },
            receipt(d),
        )),work:1}
    }
    /// 🫴️ Moves an existing authoring owner after a separately admitted metadata handoff.
    pub fn admit_source(&mut self,value:&mut Option<Fem3dSnapshotValue>,g:RetainedCloneGrant)->RetainedWorkOutcome<RetainedCloneStep,ValueError>{
        if self.pending.is_some()||value.is_none(){return RetainedWorkOutcome{result:Err(invalid()),work:0}}
        if g.maximum_items==0||g.maximum_depth==0{return RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(Default::default())),work:0}}
        *self.pending=value.take();RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,..Default::default()})),work:1}
    }
    /// 🧮️ Each demand describes the next original source, row, page, alias or fixed header transition.
    pub fn demands(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if self.closing {
            return Err(invalid());
        }
        match self.phase {
            0 => match self.admission.as_ref() {
                Some(admission) => if admission.terminal_is_empty() { Ok(fixed(2 * size_of::<Option<StagedSourceAdmission<Fem3dSnapshotValue, Fem3dSnapshotValue>>>())) } else { admission_demand(admission) },
                None => Ok(fixed(2 * size_of::<StagedSourceAdmission<Fem3dSnapshotValue, Fem3dSnapshotValue>>())),
            },
            1 => Ok(fixed(size_of::<NodeReceiver>())),
            2 => { let rx = self.nodes_receiver.as_ref().ok_or_else(invalid)?; let source = self.source.as_ref().ok_or_else(invalid)?.borrow().project(0, |s| &s.nodes); rx.demands(source, body, rx.advance_work_demand(source, body)?) },
            3 => self.nodes_receiver.as_ref().ok_or_else(invalid)?.take_demand(),
            4 => if self.nodes_receiver.as_ref().ok_or_else(invalid)?.terminal_is_empty() { Ok(fixed(2 * size_of::<Option<NodeReceiver>>())) } else { self.nodes_receiver.as_ref().ok_or_else(invalid)?.close_demands(body) },
            5 => Ok(fixed(size_of::<MaterialReceiver>())),
            6 => { let rx = self.materials_receiver.as_ref().ok_or_else(invalid)?; let source = self.source.as_ref().ok_or_else(invalid)?.borrow().project(2, |s| &s.materials); rx.demands(source, body, rx.advance_work_demand(source, body)?) },
            7 => self.materials_receiver.as_ref().ok_or_else(invalid)?.take_demand(),
            8 => if self.materials_receiver.as_ref().ok_or_else(invalid)?.terminal_is_empty() { Ok(fixed(2 * size_of::<Option<MaterialReceiver>>())) } else { self.materials_receiver.as_ref().ok_or_else(invalid)?.close_demands(body) },
            9 => self.source.as_ref().ok_or_else(invalid)?.next_take_demand(body),
            15 => Ok(fixed(2 * size_of::<Option<RetainedCloneSource<Fem3dSnapshotValue>>>())),
            10 | 11 => Ok(fixed(size_of::<usize>() + size_of::<FemNode>().max(size_of::<FemMaterial>()))),
            12 => Ok(fixed(2 * size_of::<Fem3dSnapshotValue>() + 2 * size_of::<Fem3dSnapshot>())),
            _ => Err(invalid()),
        }
    }
    /// ⏱️ Advances one granted physical frontier; every framework action runs inside one exact allocated effect of the original decoder.
    pub fn advance(&mut self, control: &mut NativeDecodeControl<'_>, body: usize, g: RetainedCloneGrant) -> RetainedWorkOutcome<RetainedCloneStep, store::NativeSnapshotFailure> {
        store::native_snapshot_turn(|work|{
        let d = self.demands(body)?;
        if !retained_clone_grant_admits(g, d) {
            return Ok(RetainedCloneStep::Progress(Default::default()));
        }
        if !(self.nodes_receiver.as_ref().is_some_and(|rx| rx.advance_pending()) || self.materials_receiver.as_ref().is_some_and(|rx| rx.advance_pending())) { control.checkpoint()?; }
        macro_rules! effect { ($units:expr; $e:ident => $run:expr) => { match work.measured(control, |c| c.with_allocated_effect(d, $units, |_, $e| $run))? { Some(turn) => turn, None => return Ok(RetainedCloneStep::Progress(Default::default())) } }; ($e:ident => $run:expr) => { effect!(ACTION_WORK; $e => $run) } }
        macro_rules! child { ($rx:ident, $out:ident, $base:expr, $at:expr, $project:expr, $ty:ty) => {{
            match self.phase - $base {
                0 => {
                    work.performed();
                    *self.$rx = Some(<$ty>::default());
                    self.phase += 1;
                    receipt(d)
                }
                1 => {
                    let source = self.source.as_ref().ok_or_else(invalid)?.borrow().project($at, $project);
                    let rx = self.$rx.as_mut().ok_or_else(invalid)?;
                    let maximum = native_work_limit(control, rx.advance_work_demand(source, body)?)?;
                    let witness = control.source_witness()?;
                    let turn = retry(rx.advance(source, control, witness, body, maximum, g));
                    let p = work.take(RetainedWorkOutcome { result: turn.result.map_err(receiving_failure), work: turn.work })?.progress();
                    if rx.ready() {
                        self.phase += 1;
                    }
                    p
                }
                2 => {
                    let rx = self.$rx.as_mut().ok_or_else(invalid)?;
                    let mut taken = None;
                    let step = effect!(effect => settle(rx.take(&mut taken, effect)).result)?;
                    *self.$out = Some(taken.ok_or_else(invalid)?);
                    self.phase += 1;
                    step.progress()
                }
                _ => {
                    let rx = self.$rx.as_mut().ok_or_else(invalid)?;
                    if rx.terminal_is_empty() {
                        work.performed();
                        self.$rx.take();
                        self.phase += 1;
                        receipt(d)
                    } else {
                        effect!(effect => settle(settled(effect, |effect, reply| rx.close_into(body, effect, reply))).result)?.progress()
                    }
                }
            }
        }} }
        let p = match self.phase {
            0 => {
                if self.admission.is_none() {
                    let value = self.pending.take().ok_or_else(invalid)?;
                    work.performed();
                    *self.admission = Some(StagedSourceAdmission::owned(value));
                    receipt(d)
                } else {
                    let admission = self.admission.as_mut().ok_or_else(invalid)?;
                    if admission.terminal_is_empty() {
                        work.performed();
                        self.admission.take();
                        if self.source.is_some() { self.phase = 1; }
                        receipt(d)
                    } else {
                        let source = &mut self.source;
                        let units = admission.advance_work_demand()?;
                        effect!(units; effect => admission_advance(admission, source, effect)).result?.progress()
                    }
                }
            }
            1..=4 => child!(nodes_receiver, nodes, 1, 0, |s| &s.nodes, NodeReceiver),
            5..=8 => child!(materials_receiver, materials, 5, 2, |s| &s.materials, MaterialReceiver),
            9 => {
                let source = self.source.as_mut().ok_or_else(invalid)?;
                let mut taken = None;
                let p = effect!(effect => settle(settled(effect, |effect, reply| source.take_authority_into(&mut taken, body, effect, reply))).result)?.progress();
                if let Some(value) = taken {
                    *self.pending = Some(value);
                }
                if self.pending.is_some() && source.terminal_is_empty() {
                    self.phase = 15;
                }
                p
            }
            15 => {
                work.performed();
                self.source.take().ok_or_else(invalid)?;
                self.phase = 10;
                receipt(d)
            }
            10 => {
                work.performed();                let row = (**self.nodes.as_ref().ok_or_else(invalid)?).get(self.validated);
                match row {
                    Some(row) => {
                        row.validate().map_err(|e| e.with_retained_progress(receipt(d)))?;
                        self.validated += 1;
                    }
                    None => {
                        self.validated = 0;
                        self.phase = 11;
                    }
                }
                receipt(d)
            }
            11 => {
                work.performed();                let row = (**self.materials.as_ref().ok_or_else(invalid)?).get(self.validated);
                match row {
                    Some(row) => {
                        row.validate().map_err(|e| e.with_retained_progress(receipt(d)))?;
                        self.validated += 1;
                    }
                    None => {
                        self.validated = 0;
                        self.phase = 12;
                    }
                }
                receipt(d)
            }
            12 => {
                work.performed();                let value = self.pending.as_mut().ok_or_else(invalid)?;
                *self.output = Some(Fem3dSnapshot {
                    nodes: self.nodes.take().ok_or_else(invalid)?,
                    materials: self.materials.take().ok_or_else(invalid)?,
                    elements: std::mem::take(&mut value.elements),
                    sections: std::mem::take(&mut value.sections),
                    solids: std::mem::take(&mut value.solids),
                    supports: std::mem::take(&mut value.supports),
                    load_cases: std::mem::take(&mut value.load_cases),
                    combinations: std::mem::take(&mut value.combinations),
                    analysis: std::mem::take(&mut value.analysis),
                    mesh: value.mesh.take(),
                });
                self.phase = 13;
                receipt(d)
            }
            _ => return Err(invalid().into()),
        };
        Ok(if self.ready() { RetainedCloneStep::Complete(p) } else { RetainedCloneStep::Progress(p) })
        })
    }
    /// 📫️ A real snapshot becomes transferable only after both row receivers and their source aliases have closed.
    pub fn ready(&self) -> bool {
        !self.closing && self.phase == 13 && self.output.is_some()
    }
    /// 📸️ Transfers only the fixed actual snapshot header; persistent pages and authored collections retain their identities.
    pub fn take_demand(&self) -> Result<RetirementDemand, ValueError> {
        if !self.ready() {
            return Err(invalid());
        }
        Ok(fixed(2 * size_of::<Option<Fem3dSnapshot>>()))
    }
    /// 📤️ Taking output leaves the original plain node/material inputs resident for funded retirement.
    pub fn take(&mut self, g: RetainedCloneGrant) -> RetainedWorkOutcome<Option<(Fem3dSnapshot, RetainedCloneProgress)>> {
        let mut work=0;let result=(||{
        let d = self.take_demand()?;
        if !retained_clone_grant_admits(g, d) {
            return Ok(None);
        }
        work=1;self.phase = 14;
        Ok(Some((self.output.take().ok_or_else(invalid)?, receipt(d))))
        })();RetainedWorkOutcome{work,result}
    }
    /// 🪫️ True once every source, receiver, page and output frontier is released.
    pub fn terminal_is_empty(&self) -> bool {
        self.pending.is_none() && self.admission.is_none() && self.source.is_none() && self.nodes_receiver.is_none() && self.materials_receiver.is_none() && self.nodes.is_none() && self.materials.is_none() && self.output.is_none() && self.retirement.is_empty()
    }
    /// 🛑️ Cancellation switches to closure without dropping source, row, page or output ownership.
    pub fn begin_close(&mut self) {
        self.closing = true;
    }
    /// ♻️ Closure demand remains usable after the work callback has cancelled.
    pub fn close_demands(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        Ok(self.close_quote(body)?.0)
    }
    /// ⛽️ Quotes the actual work of the next closure action.
    pub fn close_work(&self, body: usize) -> Result<u64, ValueError> {
        Ok(self.close_quote(body)?.1)
    }
    fn close_quote(&self, body: usize) -> Result<(RetirementDemand, u64), ValueError> {
        if !self.closing {
            return Err(invalid());
        }
        macro_rules! slot { ($rx:expr, $size:expr) => { return Ok(if $rx.terminal_is_empty() { (fixed(2 * $size), 1) } else { ($rx.close_demands(body)?, $rx.close_work_demand(body)?) }) } }
        macro_rules! owned { ($ty:ty, $present:expr) => { return Ok((self.retirement.next_owner_demands::<$ty>($present, &None, body)?, self.retirement.next_owner_work::<$ty>($present, &None, body)?)) } }
        if let (Some(admission), Some(source)) = (self.admission.as_ref(), self.source.as_ref()) { if source.publication_pending() { return Ok((admission.close_demand()?, admission.close_work_demand()?)); } }
        if let Some(rx) = self.nodes_receiver.as_ref() { slot!(rx, size_of::<Option<NodeReceiver>>()) }
        if let Some(rx) = self.materials_receiver.as_ref() { slot!(rx, size_of::<Option<MaterialReceiver>>()) }
        if self.source.as_ref().is_some_and(RetainedCloneSource::publication_pending) {
            let admission = self.admission.as_ref().ok_or_else(invalid)?;
            return Ok((admission.next_demand()?, admission.next_work_demand()?));
        }
        if let Some(source) = self.source.as_ref() {
            return Ok(if source.terminal_is_empty() { (fixed(2 * size_of::<Option<RetainedCloneSource<Fem3dSnapshotValue>>>()), 1) } else { (source.next_close_demand(body)?, source.next_close_work_demand(body)?) });
        }
        if !self.retirement.is_empty() { owned!(Fem3dSnapshotValue, false) }
        if self.admission.is_some() { owned!(StagedSourceAdmission<Fem3dSnapshotValue, Fem3dSnapshotValue>, true) }
        if self.pending.is_some() { owned!(Fem3dSnapshotValue, true) }
        if self.nodes.is_some() { owned!(Nodes, true) }
        if self.materials.is_some() { owned!(Materials, true) }
        if self.output.is_some() { owned!(Fem3dSnapshot, true) }
        Ok((Default::default(), 0))
    }
    /// 🧹️ Every source and destination frontier closes only through the supplied effect.
    fn close_poll(&mut self, mut original: Option<&mut OriginalRetirementCloseLoan<'_>>, body: usize, effect: &mut RetainedAllocationEffect<'_>) -> OriginalRetirementPoll {
        use RetainedWorkPoll::Complete;
        let g = effect.grant();
        let fail = |error: ValueError| -> OriginalRetirementPoll { Complete(RetainedWorkOutcome { result: Err(error.into()), work: 0 }) };
        let d = match self.close_demands(body) { Ok(d) => d, Err(error) => return fail(error) };
        if !retained_clone_grant_admits(g, d) {
            return Complete(RetainedWorkOutcome { result: Ok(RetainedCloneStep::Progress(Default::default())), work: 0 });
        }
        macro_rules! release { ($slot:expr) => {{
            match effect.performed(1) {
                Ok(true) => {}
                Ok(false) => return fail(ValueError::literal(ValueRefusalKind::WorkLimit, "FEM receiving shell release exceeded its work authority")),
                Err(error) => return fail(error),
            }
            $slot.take();
            return Complete(RetainedWorkOutcome { result: Ok(RetainedCloneStep::Progress(receipt(d))), work: 1 });
        }} }
        if self.source.as_ref().is_some_and(|source| source.publication_pending()) {
            if let Some(admission) = self.admission.as_mut() {
                let turn = admission.close_into(&mut self.pending, &mut self.source, body, effect);
                let result = turn.result.map(|step| step.progress());
                return Complete(RetainedWorkOutcome { result: result.map(|progress| self.finish(progress)).map_err(Into::into), work: turn.work });
            }
        }
        if let Some(rx) = self.nodes_receiver.as_mut() {
            if rx.terminal_is_empty() { release!(self.nodes_receiver) }
            return settled(effect, |effect, reply| match original.as_deref_mut() { Some(loan) => rx.close_original_into(loan, body, effect, reply), None => rx.close_into(body, effect, reply) }).map(|step| RetainedCloneStep::Progress(step.progress()));
        }
        if let Some(rx) = self.materials_receiver.as_mut() {
            if rx.terminal_is_empty() { release!(self.materials_receiver) }
            return settled(effect, |effect, reply| match original.as_deref_mut() { Some(loan) => rx.close_original_into(loan, body, effect, reply), None => rx.close_into(body, effect, reply) }).map(|step| RetainedCloneStep::Progress(step.progress()));
        }
        if self.source.as_ref().is_some_and(RetainedCloneSource::publication_pending) {
            let Some(admission) = self.admission.as_mut() else { return fail(invalid()) };
            let turn = admission.advance(&mut self.source, effect);
            return Complete(RetainedWorkOutcome { result: turn.result.map(|step| RetainedCloneStep::Progress(step.progress())).map_err(Into::into), work: turn.work });
        }
        if let Some(source) = self.source.as_mut() {
            if source.terminal_is_empty() { release!(self.source) }
            return source.close_step(body, effect).map(|step| RetainedCloneStep::Progress(step.progress()));
        }
        if !self.retirement.is_empty() {
            let poll = match original.as_deref_mut() { Some(loan) if self.retirement.requires_original_control() => self.retirement.step_original(loan, body, effect), _ => self.retirement.step_granted(body, effect) };
            return poll.map(|step| self.finish(step.progress()));
        }
        let turn = if self.admission.is_some() {
            self.retirement.begin_granted(&mut self.admission, effect)
        } else if self.pending.is_some() {
            self.retirement.begin_granted(&mut self.pending, effect)
        } else if self.nodes.is_some() {
            self.retirement.begin_granted(&mut self.nodes, effect)
        } else if self.materials.is_some() {
            self.retirement.begin_granted(&mut self.materials, effect)
        } else if self.output.is_some() {
            self.retirement.begin_granted(&mut self.output, effect)
        } else {
            return Complete(RetainedWorkOutcome { result: Ok(RetainedCloneStep::Complete(Default::default())), work: 0 });
        };
        Complete(RetainedWorkOutcome { result: turn.result.map(|step| self.finish(step.map_or_else(Default::default, |step| step.progress()))).map_err(Into::into), work: turn.work })
    }
    /// 🧹️ Every source and destination frontier closes only through the supplied effect.
    pub fn close_step(&mut self, body: usize, effect: &mut RetainedAllocationEffect<'_>) -> RetirementStep {
        Self::retirement_step(self.close_poll(None, body, effect))
    }
    /// 🧵️ Closes through the original decode owner's loan, which every child with a pending original birth or control requires.
    fn close_original_step(&mut self, original: &mut OriginalRetirementCloseLoan<'_>, body: usize, effect: &mut RetainedAllocationEffect<'_>) -> RetirementStep {
        Self::retirement_step(self.close_poll(Some(original), body, effect))
    }
    fn retirement_step(poll: OriginalRetirementPoll) -> RetirementStep {
        match poll {
            RetainedWorkPoll::Pending { work } => RetirementStep::Pending(work),
            RetainedWorkPoll::Complete(turn) => match turn.result {
                Err(error) => RetirementStep::Failure(error, turn.work),
                Ok(RetainedCloneStep::Complete(progress)) if progress == RetainedCloneProgress::default() => RetirementStep::Complete(turn.work),
                Ok(RetainedCloneStep::Progress(progress) | RetainedCloneStep::Complete(progress)) => RetirementStep::Progress(progress, turn.work),
            },
        }
    }
    fn finish(&self, p: RetainedCloneProgress) -> RetainedCloneStep {
        if self.terminal_is_empty() { RetainedCloneStep::Complete(p) } else { RetainedCloneStep::Progress(p) }
    }
}
impl RetireOwned for Fem3dReceiving {
    type RetirementCursor = Self;
    fn retirement_seed(mut self) -> Self {
        self.begin_close();
        self
    }
    fn controlled_retirement_supported() -> bool {
        true
    }
}
impl RetirementCursor for Fem3dReceiving {
    fn next_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        self.close_demands(body)
    }
    fn next_computational_work(&self, body: usize) -> Result<u64, ValueError> {
        self.close_work(body)
    }
    semio_framework_value::native_retirement_reply!();
    fn terminal_is_empty(&self) -> bool {
        Self::terminal_is_empty(self)
    }
    fn next_depth_demand(&self) -> Result<usize, ValueError> {
        Ok(self.close_demands(usize::MAX)?.depth)
    }
    fn next_work_byte_demand(&self) -> Result<usize, ValueError> {
        Ok(self.close_demands(usize::MAX)?.copy_bytes)
    }
    fn next_selected_work_byte_demand(&self, body: usize) -> Result<usize, ValueError> {
        Ok(self.close_demands(body)?.copy_bytes)
    }
    fn next_close_byte_demand(&self) -> Option<usize> {
        self.close_demands(usize::MAX).ok().map(|demand| demand.release_bytes)
    }
    fn next_birth_bytes(&self, body: usize) -> Option<usize> {
        self.close_demands(body).ok().map(|demand| demand.capacity_bytes)
    }
    fn terminal_release_bytes(&self) -> Option<usize> {
        Some(size_of::<Self>())
    }
    fn requires_original_birth(&self) -> bool {
        if let Some(rx) = self.nodes_receiver.as_ref() { return rx.requires_original_birth(); }
        if let Some(rx) = self.materials_receiver.as_ref() { return rx.requires_original_birth(); }
        self.source.is_none() && self.retirement.requires_original_birth()
    }
    fn requires_original_control(&self) -> bool {
        if let Some(rx) = self.nodes_receiver.as_ref() { return rx.requires_original_control(); }
        if let Some(rx) = self.materials_receiver.as_ref() { return rx.requires_original_control(); }
        self.source.is_none() && self.retirement.requires_original_control()
    }
    fn close_original_birth_step(&mut self, original: &mut OriginalRetirementCloseLoan<'_>, grant: RetainedCloneGrant) -> RetirementStep {
        let poll = if let Some(rx) = self.nodes_receiver.as_mut() { rx.close_original_birth_step(original, grant) } else if let Some(rx) = self.materials_receiver.as_mut() { rx.close_original_birth_step(original, grant) } else { self.retirement.step_original_birth(original, grant) };
        Self::retirement_step(poll)
    }
    fn close_original_step(&mut self, original: &mut OriginalRetirementCloseLoan<'_>, body: usize, effect: &mut RetainedAllocationEffect<'_>) -> RetirementStep {
        Fem3dReceiving::close_original_step(self, original, body, effect)
    }
}
impl Drop for Fem3dReceiving {
    fn drop(&mut self) {
        assert!(self.terminal_is_empty() || std::thread::panicking(), "FEM receiving requires original funded closure");
    }
}
