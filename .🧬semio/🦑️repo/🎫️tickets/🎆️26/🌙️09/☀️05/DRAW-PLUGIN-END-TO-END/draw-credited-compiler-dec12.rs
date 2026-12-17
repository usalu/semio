//! 🔗 Marks exactly the authored Trace operands and raster asset positions.

use super::graph_shape::{asset_name, CreditedOperand, CreditedRoute, GraphShape, GraphWalk};
use super::name_index::{NameKind, NameMode, NameAnswer, RasterNameCursor, RasterNameIndex};
use super::{SelectedRasterScope, update};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, ValueError};
use semio_framework_value::paged::Utf8Text;
use semio_s_artifact_draw_drawing_model::{layer_base, snapshot::DrawingSnapshot};
use semio_s_artifact_draw_drawing_scene::preparation::DrawingSceneSource;

#[derive(Default, semio_framework_value::RetireOwned)]
pub(super) struct ScopeScratch {
    shape: GraphShape,
    index: RasterNameIndex,
}

#[derive(Default)]
enum Phase {
    #[default]
    Walk,
    Reserve,
    Init,
    Layers,
    Assets,
    Boolean,
    Mark(usize),
    Inherit,
    InheritParent,
    InheritUpdate,
    Roster,
    Select,
    Clear(ClearTarget),
    Done,
}

#[derive(Clone, Copy)]
enum ClearTarget { NextLayer, NextAsset, BooleanNext, BooleanEnd, Mark(usize), Inherit }

#[derive(Clone, Copy)]
enum Query { Layer(usize), Asset(usize), Operand(usize, usize), Raster(usize) }

#[derive(Default)]
pub(super) struct ScopeCompiler {
    phase: Phase,
    walk: GraphWalk,
    cursor: Option<RasterNameCursor>,
    query_route: CreditedRoute,
    candidate_route: CreditedRoute,
    operand: CreditedOperand,
    parent: Option<usize>,
    inherited: bool,
    roster: Option<(u32,bool)>,
    at: usize,
    edge: usize,
    edge_count: usize,
    assets: [u64; 16],
}

fn inline_progress(effect: &mut RetainedAllocationEffect<'_>, bytes: usize) -> Result<Option<RetainedCloneProgress>, ValueError> {
    let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() };
    Ok((progress.fits(effect.grant()) && effect.grant().maximum_depth > 0 && effect.remaining_work_units()? > 0 && effect.performed(1)?).then_some(progress))
}

impl ScopeCompiler {
    pub(super) fn selects(&self, index: usize) -> bool {
        self.assets.get(index / 64).is_some_and(|bits| bits & (1u64 << (index % 64)) != 0)
    }

    fn set_asset(&mut self, index: usize) -> Result<(), ValueError> {
        let bits = self.assets.get_mut(index / 64)
            .ok_or_else(|| ValueError::invariant("snapshot raster asset ordinal exceeds scene limit"))?;
        *bits |= 1u64 << (index % 64);
        Ok(())
    }

    fn asset_work(snapshot: &DrawingSnapshot, ordinal: usize) -> Result<(u64,usize), ValueError> {
        let list = snapshot.assets.retained_entries();
        Ok((list.get_source_work_demand(ordinal).map_err(ValueError::from)?, list.next_get_depth_demand(ordinal).map_err(ValueError::from)?))
    }
    fn asset<'a>(snapshot: &'a DrawingSnapshot, ordinal: usize, work: u64, effect: &mut RetainedAllocationEffect<'_>) -> Result<&'a dyn Utf8Text, ValueError> {
        if !effect.performed(work)? { return Err(ValueError::invariant("snapshot asset lookup exceeded Work")); }
        let turn = snapshot.assets.retained_entries().get_source_step(ordinal, work);
        if turn.work != u128::from(work) { return Err(ValueError::invariant("snapshot asset lookup quote changed")); }
        let (key,_) = turn.result.map_err(ValueError::from)?.ok_or_else(|| ValueError::invariant("snapshot asset changed"))?;
        Ok(key as &dyn Utf8Text)
    }
    fn begin_or_step<'a>(
        &mut self, scratch: &mut ScopeScratch, snapshot: &'a DrawingSnapshot,
        kind: NameKind, ordinal: usize, mode: NameMode, query: Query,
        effect: &mut RetainedAllocationEffect<'_>,
    ) -> Result<(Option<NameAnswer>, RetainedCloneProgress), ValueError> {
        let query_ordinal = match query { Query::Layer(n)|Query::Raster(n)|Query::Operand(n,_) => Some(n), Query::Asset(_) => None };
        if let Some(n) = query_ordinal {
            if self.query_route.ordinal().is_none() { return Ok((None, self.query_route.select(&scratch.shape,n,effect)?)); }
            if self.query_route.ordinal() != Some(n) { return Err(ValueError::invariant("snapshot query route changed")); }
        } else if self.query_route.ordinal().is_some() { return Err(ValueError::invariant("snapshot asset query retained layer route")); }
        let Some(cursor) = self.cursor.as_mut() else {
            let Some(progress) = inline_progress(effect, std::mem::size_of::<Option<RasterNameCursor>>())? else { return Ok((None, Default::default())); };
            let mut cursor=RasterNameCursor::default(); cursor.start(kind,ordinal,mode)?; self.cursor=Some(cursor); return Ok((None,progress));
        };
        let candidate=cursor.candidate_key();
        let candidate_layer=match candidate { Some((NameKind::Layer,n)) => Some(n), _ => None };
        if self.candidate_route.ordinal().is_some() && self.candidate_route.ordinal()!=candidate_layer {
            return Ok((None,self.candidate_route.clear(effect)?));
        }
        if let Some(n)=candidate_layer { if self.candidate_route.ordinal().is_none(){return Ok((None,self.candidate_route.select(&scratch.shape,n,effect)?));} }
        let (query_work,query_depth)=match query {
            Query::Layer(_)|Query::Raster(_) => (self.query_route.work()?,self.query_route.depth()),
            Query::Operand(_,_) => (self.operand.work(&self.query_route)?,self.operand.depth(&self.query_route)),
            Query::Asset(n)=>Self::asset_work(snapshot,n)?,
        };
        let (candidate_work,candidate_depth)=match candidate {
            Some((NameKind::Layer,_))=>(self.candidate_route.work()?,self.candidate_route.depth()),
            Some((NameKind::Asset,n))=>Self::asset_work(snapshot,n)?,None=>(0,0),
        };
        let work=query_work.checked_add(candidate_work).and_then(|n|n.checked_add(1)).ok_or_else(||ValueError::invariant("snapshot name work overflow"))?;
        let extra=std::mem::size_of::<Option<RasterNameCursor>>() + std::mem::size_of::<Phase>() + 4*std::mem::size_of::<usize>();
        let grant=effect.grant();let Some(copy)=grant.maximum_copy_bytes.checked_sub(extra) else{return Ok((None,Default::default()))};
        let minimum=std::mem::size_of::<RasterNameCursor>().max(semio_framework_value::scratch_hash::ScratchHashMap::<(u8,u64),usize>::slot_bytes());
        if grant.maximum_items==0||grant.maximum_depth<query_depth.max(candidate_depth).max(1)||copy<minimum||effect.remaining_work_units()?<work{return Ok((None,Default::default()))}
        let query_key=match query {
            Query::Layer(_)=>&layer_base(self.query_route.resolve(snapshot,effect)?.ok_or_else(||ValueError::invariant("snapshot query route refused"))?).id as &dyn Utf8Text,
            Query::Raster(_)=>asset_name(self.query_route.resolve(snapshot,effect)?.ok_or_else(||ValueError::invariant("snapshot raster route refused"))?)?,
            Query::Operand(_,_)=>self.operand.resolve(&self.query_route,snapshot,effect)?.ok_or_else(||ValueError::invariant("snapshot operand route refused"))?,
            Query::Asset(n)=>Self::asset(snapshot,n,query_work,effect)?,
        };
        let candidate_key=match candidate {
            Some((NameKind::Layer,_))=>Some(&layer_base(self.candidate_route.resolve(snapshot,effect)?.ok_or_else(||ValueError::invariant("snapshot candidate route refused"))?).id as &dyn Utf8Text),
            Some((NameKind::Asset,n))=>Some(Self::asset(snapshot,n,candidate_work,effect)?),None=>None,
        };
        let turn=cursor.step(&mut scratch.index,query_key,&mut effect.nested(semio_framework_value::RetainedCloneGrant{maximum_copy_bytes:copy,..grant}),|_,_|candidate_key.ok_or_else(||ValueError::invariant("snapshot candidate unavailable"))).result?;
        let outcome=turn.answer;let mut progress=turn.progress;if outcome.is_some(){self.cursor=None}if progress!=RetainedCloneProgress::default()||outcome.is_some(){progress.copied_bytes+=extra}Ok((outcome,progress))
    }

    pub(super) fn step(
        &mut self,
        scratch: &mut ScopeScratch,
        snapshot: &DrawingSnapshot,
        scope: &mut SelectedRasterScope,
        effect: &mut RetainedAllocationEffect<'_>,
    ) -> Result<(bool, RetainedCloneProgress), ValueError> {
        const NEXT: usize = 6 * std::mem::size_of::<usize>();
        if matches!(self.phase, Phase::Done) { return Ok((true, Default::default())); }
        if effect.grant().maximum_items == 0 || effect.remaining_work_units()? == 0 { return Ok((false, Default::default())); }
        match self.phase {
            Phase::Walk => {
                let g=effect.grant();let extra=std::mem::size_of::<Phase>();let Some(copy)=g.maximum_copy_bytes.checked_sub(extra)else{return Ok((false,Default::default()))};
                let (done, mut progress) = self.walk.step(&mut scratch.shape, snapshot, &mut effect.nested(semio_framework_value::RetainedCloneGrant{maximum_copy_bytes:copy,..g}))?;
                if done { self.phase = Phase::Reserve; progress.copied_bytes+=extra; }
                Ok((false, progress))
            }
            Phase::Reserve => {
                let assets = snapshot.asset_count();
                if assets > self.assets.len() * 64 {
                    return Err(ValueError::invariant("snapshot raster asset count exceeds scene limit"));
                }
                let keys = scratch.shape.rows.len().checked_add(assets)
                    .ok_or_else(|| ValueError::invariant("snapshot name count overflow"))?;
                let g=effect.grant();let extra=std::mem::size_of::<Phase>();let Some(copy)=g.maximum_copy_bytes.checked_sub(extra)else{return Ok((false,Default::default()))};
                let mut progress = scratch.index.reserve(keys, &mut effect.nested(semio_framework_value::RetainedCloneGrant{maximum_copy_bytes:copy,..g})).result?;
                if progress.copied_items != 0 { self.phase = Phase::Init; progress.copied_bytes+=extra; }
                Ok((false, progress))
            }
            Phase::Init => {
                if scratch.index.initialized(){let Some(progress)=inline_progress(effect,std::mem::size_of::<Phase>())? else{return Ok((false,Default::default()))};self.phase=Phase::Layers;return Ok((false,progress))}
                let g=effect.grant();let extra=std::mem::size_of::<Phase>();let Some(copy)=g.maximum_copy_bytes.checked_sub(extra)else{return Ok((false,Default::default()))};
                let mut progress = scratch.index.initialize(&mut effect.nested(semio_framework_value::RetainedCloneGrant{maximum_copy_bytes:copy,..g})).result?;
                if scratch.index.initialized() && progress.copied_items != 0 { self.phase = Phase::Layers; progress.copied_bytes+=extra; }
                Ok((false, progress))
            }
            Phase::Layers | Phase::Assets => {
                let layer = matches!(self.phase, Phase::Layers);
                let kind = if layer { NameKind::Layer } else { NameKind::Asset };
                let limit = if layer { scratch.shape.rows.len() } else { snapshot.asset_count() };
                let at = self.at;
                if at == limit {
                    let Some(progress) = inline_progress(effect, NEXT)? else {return Ok((false, Default::default()))};
                    self.at = 0;
                    self.phase = if layer { Phase::Assets } else { Phase::Boolean };
                    return Ok((false, progress));
                }
                let query=if layer{Query::Layer(at)}else{Query::Asset(at)};
                let (outcome, progress) = self.begin_or_step(scratch,snapshot,kind,at,NameMode::Insert,query,effect)?;
                match outcome {
                    Some(NameAnswer::Inserted) => self.phase=Phase::Clear(if layer {ClearTarget::NextLayer} else {ClearTarget::NextAsset}),
                    Some(_) => return Err(ValueError::invariant("snapshot raster scope duplicate name").with_retained_progress(progress)),
                    None => (),
                }
                Ok((false, progress))
            }
            Phase::Boolean => {
                if self.at == scratch.shape.rows.len() {
                    let Some(progress)=inline_progress(effect,NEXT)? else{return Ok((false,Default::default()))};self.at=0;self.phase=Phase::Inherit;return Ok((false,progress));
                }
                if self.query_route.ordinal().is_none(){let progress=self.query_route.select(&scratch.shape,self.at,effect)?;return Ok((false,progress))}
                if self.query_route.ordinal()!=Some(self.at){return Err(ValueError::invariant("snapshot Boolean route changed"))}
                if self.query_route.boolean()!=Some(true){let Some(progress)=inline_progress(effect,NEXT)? else{return Ok((false,Default::default()))};self.phase=Phase::Clear(ClearTarget::BooleanNext);return Ok((false,progress))}
                if !self.operand.prepared(){
                    let grant=effect.grant();let Some(copy)=grant.maximum_copy_bytes.checked_sub(NEXT) else{return Ok((false,Default::default()))};
                    let (found,mut progress)=self.operand.prepare(&self.query_route,snapshot,self.edge,&mut effect.nested(semio_framework_value::RetainedCloneGrant{maximum_copy_bytes:copy,..grant}))?;
                    if found==Some(false){self.phase=Phase::Clear(ClearTarget::BooleanEnd);progress.copied_bytes+=NEXT}
                    return Ok((false,progress))
                }
                let (outcome,progress)=self.begin_or_step(scratch,snapshot,NameKind::Layer,0,NameMode::Find,Query::Operand(self.at,self.edge),effect)?;
                match outcome{Some(NameAnswer::Found(target))=>{self.edge_count+=1;if self.edge_count>32_768{return Err(ValueError::invariant("snapshot raster scope reference limit exceeded").with_retained_progress(progress))}self.phase=Phase::Clear(ClearTarget::Mark(target))},Some(_)=>return Err(ValueError::invariant("snapshot Boolean operand missing").with_retained_progress(progress)),None=>()};Ok((false,progress))
            }
            Phase::Mark(target) => {
                let work=scratch.shape.rows.get_source_work_demand(target).map_err(ValueError::from)?;if effect.remaining_work_units()?<work{return Ok((false,Default::default()))}
                let g=effect.grant();let Some(copy)=g.maximum_copy_bytes.checked_sub(NEXT)else{return Ok((false,Default::default()))};
                let (done, mut progress) = update(&mut scratch.shape.rows, target, &mut effect.nested(semio_framework_value::RetainedCloneGrant{maximum_copy_bytes:copy,..g}), |row| row.dependency.require_operand())?;
                if done { self.edge += 1; self.phase = Phase::Boolean; progress.copied_bytes+=NEXT; }
                Ok((false, progress))
            }
            Phase::Inherit => {
                if self.at==scratch.shape.rows.len(){let Some(progress)=inline_progress(effect,NEXT)? else{return Ok((false,Default::default()))};self.phase=Phase::Done;return Ok((true,progress))}
                let rows=&scratch.shape.rows;let cost=rows.get_source_work_demand(self.at).map_err(ValueError::from)?;let depth=rows.next_get_depth_demand(self.at).map_err(ValueError::from)?;
                let progress=RetainedCloneProgress{copied_items:1,copied_bytes:NEXT,..Default::default()};let g=effect.grant();let total=cost.checked_add(1).ok_or_else(||ValueError::invariant("snapshot row work overflow"))?;
                if !progress.fits(g)||g.maximum_depth<depth||effect.remaining_work_units()?<total{return Ok((false,Default::default()))}if !effect.performed(total)?{return Err(ValueError::invariant("snapshot row exceeded Work"))}
                let turn=rows.get_source_step(self.at,cost);if turn.work!=u128::from(cost){return Err(ValueError::invariant("snapshot row quote changed"))}let row=turn.result.map_err(ValueError::from)?.ok_or_else(||ValueError::invariant("snapshot row missing"))?;self.parent=row.dependency.parent;self.phase=Phase::InheritParent;Ok((false,progress))
            }
            Phase::InheritParent => {
                let rows=&scratch.shape.rows;let (cost,depth)=if let Some(parent)=self.parent{(rows.get_source_work_demand(parent).map_err(ValueError::from)?,rows.next_get_depth_demand(parent).map_err(ValueError::from)?)}else{(0,1)};
                let progress=RetainedCloneProgress{copied_items:1,copied_bytes:NEXT,..Default::default()};let g=effect.grant();let total=cost.checked_add(1).ok_or_else(||ValueError::invariant("snapshot parent work overflow"))?;
                if !progress.fits(g)||g.maximum_depth<depth||effect.remaining_work_units()?<total{return Ok((false,Default::default()))}if !effect.performed(total)?{return Err(ValueError::invariant("snapshot parent exceeded Work"))}
                self.inherited=if let Some(parent)=self.parent{let turn=rows.get_source_step(parent,cost);if turn.work!=u128::from(cost){return Err(ValueError::invariant("snapshot parent quote changed"))}turn.result.map_err(ValueError::from)?.ok_or_else(||ValueError::invariant("snapshot parent missing"))?.dependency.carries_geometry_to_children()}else{false};self.phase=Phase::InheritUpdate;Ok((false,progress))
            }
            Phase::InheritUpdate => {
                let rows=&mut scratch.shape.rows;let work=rows.get_source_work_demand(self.at).map_err(ValueError::from)?;if effect.remaining_work_units()?<work{return Ok((false,Default::default()))}
                let g=effect.grant();let Some(copy)=g.maximum_copy_bytes.checked_sub(NEXT)else{return Ok((false,Default::default()))};
                let(done,mut progress)=update(rows,self.at,&mut effect.nested(semio_framework_value::RetainedCloneGrant{maximum_copy_bytes:copy,..g}),|row|row.dependency.inherit_operand(self.inherited))?;if done{self.phase=Phase::Roster;progress.copied_bytes+=NEXT}Ok((false,progress))
            }
            Phase::Roster => {
                if self.roster.is_none(){
                    let rows=&scratch.shape.rows;let cost=rows.get_source_work_demand(self.at).map_err(ValueError::from)?;let depth=rows.next_get_depth_demand(self.at).map_err(ValueError::from)?;
                    let progress=RetainedCloneProgress{copied_items:1,copied_bytes:NEXT,..Default::default()};let g=effect.grant();let total=cost.checked_add(1).ok_or_else(||ValueError::invariant("snapshot roster work overflow"))?;
                    if !progress.fits(g)||g.maximum_depth<depth||effect.remaining_work_units()?<total{return Ok((false,Default::default()))}if !effect.performed(total)?{return Err(ValueError::invariant("snapshot roster exceeded Work"))}
                    let turn=rows.get_source_step(self.at,cost);if turn.work!=u128::from(cost){return Err(ValueError::invariant("snapshot roster quote changed"))}let row=turn.result.map_err(ValueError::from)?.ok_or_else(||ValueError::invariant("snapshot roster row missing"))?;let packed=row.dependency.packed().ok_or_else(||ValueError::invariant("snapshot raster extent invalid"))?;self.roster=Some((packed,row.dependency.raster_selected()));return Ok((false,progress))
                }
                let (packed,selected)=self.roster.unwrap();let g=effect.grant();let Some(copy)=g.maximum_copy_bytes.checked_sub(NEXT)else{return Ok((false,Default::default()))};
                let work=if scope.nodes.has_reserved_slot(){scope.nodes.push_reserved_source_work_demand().map_err(ValueError::from)?}else{scope.nodes.reserve_one_work_demand().map_err(ValueError::from)?};if effect.remaining_work_units()?<work{return Ok((false,Default::default()))}
                let(done,mut progress)=scope.push_node(packed,&mut effect.nested(semio_framework_value::RetainedCloneGrant{maximum_copy_bytes:copy,..g}))?;if done{self.roster=None;progress.copied_bytes+=NEXT;if selected{self.phase=Phase::Select}else{self.at+=1;self.phase=Phase::Inherit}}Ok((false,progress))
            }
            Phase::Select => {
                let at = self.at;
                let (outcome, progress) = self.begin_or_step(scratch,snapshot,NameKind::Asset,0,NameMode::Find,Query::Raster(at),effect)?;
                match outcome {
                    Some(NameAnswer::Found(index)) => {
                        self.set_asset(index)?;
                        self.at += 1;
                        self.phase = Phase::Clear(ClearTarget::Inherit);
                    }
                    Some(_) => return Err(ValueError::invariant("snapshot raster key missing").with_retained_progress(progress)),
                    None => (),
                }
                Ok((false, progress))
            }
            Phase::Clear(target) => {
                if self.operand.prepared(){return Ok((false,self.operand.clear(effect)?))}
                if self.candidate_route.ordinal().is_some(){return Ok((false,self.candidate_route.clear(effect)?))}
                if self.query_route.ordinal().is_some(){return Ok((false,self.query_route.clear(effect)?))}
                let Some(progress)=inline_progress(effect,NEXT)? else{return Ok((false,Default::default()))};
                self.phase=match target{ClearTarget::NextLayer=>{self.at+=1;Phase::Layers},ClearTarget::NextAsset=>{self.at+=1;Phase::Assets},ClearTarget::BooleanNext=>{self.at+=1;Phase::Boolean},ClearTarget::BooleanEnd=>{self.at+=1;self.edge=0;Phase::Boolean},ClearTarget::Mark(target)=>Phase::Mark(target),ClearTarget::Inherit=>Phase::Inherit};Ok((false,progress))
            }
            Phase::Done => Ok((true, Default::default())),
        }
    }
}
