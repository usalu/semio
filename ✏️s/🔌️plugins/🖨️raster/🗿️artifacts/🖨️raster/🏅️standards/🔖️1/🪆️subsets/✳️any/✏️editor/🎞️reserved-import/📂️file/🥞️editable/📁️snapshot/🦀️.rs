//! 📁️ Assembles a newly opened Photoshop document from its complete, privately prepared edit.
use semio_framework_value::{
    retained_clone::{retained_clone_grant_admits, RetainedCloneClose}, RetainedAllocationEffect,
    RetainedCloneProgress, RetainedCloneStep, RetainedWorkPoll, RetirementDemand, RetirementPollExit, ValueError,
    ValueRefusalKind,
};
use semio_s_artifact_raster_raster_io_psd::{RasterPsdAssetChildWork, RASTER_PSD_MAXIMUM_EDITABLE_RECORDS};
use semio_s_artifact_raster_raster_model::{
    snapshot::RasterSnapshot, RasterAssetChild, RasterLayerNode, RasterOwnedMap, RasterOwnedMapInsert,
};
use semio_s_artifact_raster_raster_mutations::RasterMutation;
use std::mem::size_of;

const LOOKUP_WORK: u64 = 512;

fn invalid(message: &'static str) -> ValueError { ValueError::invariant(message) }

fn group<'a>(layers: &'a [RasterLayerNode], parent: &str) -> Option<&'a Vec<RasterLayerNode>> {
    for layer in layers {
        if let RasterLayerNode::Group { id, children, .. } = layer {
            if id == parent { return Some(children); }
            if let Some(found) = group(children, parent) { return Some(found); }
        }
    }
    None
}

fn group_mut<'a>(layers: &'a mut [RasterLayerNode], parent: &str) -> Option<&'a mut Vec<RasterLayerNode>> {
    for layer in layers {
        if let RasterLayerNode::Group { id, children, .. } = layer {
            if id == parent { return Some(children); }
            if let Some(found) = group_mut(children, parent) { return Some(found); }
        }
    }
    None
}

fn layer_backing(layers: &Vec<RasterLayerNode>) -> usize {
    if layers.len() < layers.capacity() {
        0
    } else {
        (layers.capacity().max(2) * 2).min(RASTER_PSD_MAXIMUM_EDITABLE_RECORDS)
            * size_of::<RasterLayerNode>()
    }
}

fn demand(copy_bytes: usize, capacity_bytes: usize, release_bytes: usize) -> RetirementDemand {
    RetirementDemand { copy_bytes, capacity_bytes, release_bytes, depth: 2, ..Default::default() }
}

/// 🧵️ Holds the isolated document until every decoded asset and layer has been installed.
pub struct PsdFileSnapshotWork {
    draft: Option<RasterSnapshot>,
    rows: Option<Vec<RasterMutation>>,
    pending: Option<RasterMutation>,
    asset: Option<RasterAssetChild>,
    child: RasterPsdAssetChildWork,
    close: RetainedCloneClose,
    reversed: bool,
    reverse_at: usize,
    asset_installed: bool,
    closing: bool,
}

impl PsdFileSnapshotWork {
    /// 📦️ Receives the empty document and a complete batch without allocating or cloning.
    pub fn new(snapshot: RasterSnapshot, rows: Vec<RasterMutation>) -> Self {
        Self {
            draft: Some(snapshot), rows: Some(rows), pending: None, asset: None,
            child: RasterPsdAssetChildWork::default(), close: RetainedCloneClose::default(),
            reversed: false, reverse_at: 0, asset_installed: false, closing: false,
        }
    }

    /// 📐️ Quotes one bounded structural operation before touching document storage.
    pub fn next_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if self.closing { return self.close_demands(body); }
        if !self.close.is_empty() || self.asset_installed { return self.close_pending_demands(body); }
        if self.is_ready() { return Ok(demand(size_of::<Option<RasterSnapshot>>(), 0, 0)); }
        let draft = self.draft.as_ref().ok_or_else(|| invalid("Photoshop snapshot is unavailable"))?;
        if !self.reversed {
            return Ok(demand(2 * size_of::<RasterMutation>(), 0, 0));
        }
        let need = match self.pending.as_ref() {
            Some(RasterMutation::AddLayerAsset(row)) if self.asset.is_none() => return self.child.next_demand(&row.asset_id),
            Some(RasterMutation::AddLayerAsset(row)) if draft.assets.page_required_for_insert(&row.asset_id) => {
                demand(0, RasterOwnedMap::<RasterAssetChild>::conservative_page_credit_bytes(), 0)
            }
            Some(RasterMutation::AddLayerAsset(_)) => demand(size_of::<RasterAssetChild>() + size_of::<String>(), 0, 0),
            Some(RasterMutation::CreateLayer(row)) => {
                let layers = match row.parent_id.as_deref() {
                    Some(parent) => group(&draft.layers, parent).ok_or_else(|| invalid("Photoshop layer parent is unavailable"))?,
                    None => &draft.layers,
                };
                let bytes = layer_backing(layers);
                let old = if bytes == 0 { 0 } else { layers.capacity() * size_of::<RasterLayerNode>() };
                demand(size_of::<RasterMutation>() + size_of::<RasterLayerNode>() + old, bytes, old + size_of::<RasterLayerNode>() + row.parent_id.as_ref().map_or(0, String::capacity))
            }
            Some(_) => return Err(invalid("Unexpected mutation in a newly opened Photoshop document")),
            None if self.rows.as_ref().is_some_and(Vec::is_empty) => return self.close.next_owner_demands::<Vec<RasterMutation>>(true, &None, body),
            None => demand(size_of::<RasterMutation>(), 0, 0),
        };
        Ok(need)
    }

    /// ⏭️ Installs one complete asset or layer or advances an original internal owner.
    pub fn advance(&mut self, body: usize, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, ValueError> {
        if self.closing || self.draft.is_none() { return Err(invalid("Photoshop snapshot is closed")); }
        if self.is_ready() { return Ok(RetainedCloneProgress::default()); }
        let need = self.next_demand(body)?;
        let grant = effect.grant();
        if grant.maximum_items == 0 || !retained_clone_grant_admits(grant, need) {
            return Ok(RetainedCloneProgress::default());
        }
        if !self.close.is_empty() {
            let progress = match self.close.step_granted(body, effect) {
                RetainedWorkPoll::Pending { .. } => RetainedCloneProgress::default(),
                RetainedWorkPoll::Complete(turn) => turn.result.map_err(|error| error.into_value_error())?.progress(),
            };
            if self.close.is_empty() { self.asset_installed = false; }
            return Ok(progress);
        }
        if self.asset_installed {
            let result = self.close.begin_granted(&mut self.pending, effect).result?;
            if self.pending.is_none() && self.close.is_empty() { self.asset_installed = false; }
            return Ok(result.map_or_else(RetainedCloneProgress::default, |step| step.progress()));
        }
        if !self.reversed {
            let rows = self.rows.as_mut().expect("Photoshop rows must remain before the first turn");
            if !effect.performed(1)? { return Ok(RetainedCloneProgress::default()); }
            if self.reverse_at < rows.len() / 2 {
                let from_end = rows.len() - self.reverse_at - 1;
                rows.swap(self.reverse_at, from_end);
                self.reverse_at += 1;
            }
            self.reversed = self.reverse_at == rows.len() / 2;
        } else if let Some(row) = self.pending.as_ref() {
            match row {
                RasterMutation::AddLayerAsset(row) if self.asset.is_none() => {
                    return self.child.advance(&row.asset_id, &row.asset, &mut self.asset, effect);
                }
                RasterMutation::AddLayerAsset(row) => {
                    let assets = &mut self.draft.as_mut().unwrap().assets;
                    if assets.contains_key(&row.asset_id) { return Err(invalid("Duplicate Photoshop asset identity")); }
                    assets.validate_additional_unique_entries(1).map_err(invalid)?;
                    if need.capacity_bytes != 0 {
                        if effect.actual().is_some() || !effect.performed(LOOKUP_WORK)? {
                            return Ok(RetainedCloneProgress::default());
                        }
                        assets.admit_one_page().map_err(invalid)?;
                        *effect.actual() = Some(need.capacity_bytes);
                    } else {
                        if !effect.performed(LOOKUP_WORK)? { return Ok(RetainedCloneProgress::default()); }
                        let Some(RasterMutation::AddLayerAsset(row)) = self.pending.as_mut() else { unreachable!() };
                        let child = self.asset.take().unwrap();
                        let id = std::mem::take(&mut row.asset_id);
                        match assets.insert_pre_admitted(id, child) {
                            Ok(RasterOwnedMapInsert::Inserted) => self.asset_installed = true,
                            Err(refused) => {
                                self.asset = Some(refused.value);
                                row.asset_id = refused.key;
                                return Err(invalid(refused.reason));
                            }
                            Ok(RasterOwnedMapInsert::Replaced(_)) => unreachable!("checked unique Photoshop asset"),
                        }
                        self.child = RasterPsdAssetChildWork::default();
                    }
                }
                RasterMutation::CreateLayer(row) => {
                    let draft = self.draft.as_mut().unwrap();
                    let layers = match row.parent_id.as_deref() {
                        Some(parent) => group_mut(&mut draft.layers, parent).ok_or_else(|| invalid("Photoshop layer parent is unavailable"))?,
                        None => &mut draft.layers,
                    };
                    if row.index != layers.len() || layers.len() >= RASTER_PSD_MAXIMUM_EDITABLE_RECORDS {
                        return Err(invalid("Photoshop layer order is outside its original plan"));
                    }
                    if effect.actual().is_some() || !effect.performed(LOOKUP_WORK)? {
                        return Ok(RetainedCloneProgress::default());
                    }
                    let old = layers.capacity() * size_of::<RasterLayerNode>();
                    let (capacity, released) = if need.capacity_bytes != 0 {
                        let length = need.capacity_bytes / size_of::<RasterLayerNode>();
                        layers.try_reserve_exact(length - layers.len()).map_err(|_| ValueError::literal(ValueRefusalKind::AllocationFailed, "Photoshop layer backing could not be allocated"))?;
                        let bytes = layers.capacity() * size_of::<RasterLayerNode>();
                        *effect.actual() = Some(bytes);
                        (bytes, old)
                    } else { (0, 0) };
                    let Some(RasterMutation::CreateLayer(row)) = self.pending.take() else { unreachable!() };
                    layers.push(*row.layer);
                    return Ok(RetainedCloneProgress {
                        copied_items: 1, copied_bytes: need.copy_bytes, retained_capacity_bytes: capacity,
                        released_bytes: released + size_of::<RasterLayerNode>() + row.parent_id.as_ref().map_or(0, String::capacity),
                    });
                }
                _ => return Err(invalid("Unexpected Photoshop snapshot mutation")),
            }
        } else {
            let rows = self.rows.as_mut().expect("Photoshop rows kept until retirement");
            if rows.is_empty() {
                let step = self.close.begin_granted(&mut self.rows, effect).result?;
                return Ok(step.map_or_else(RetainedCloneProgress::default, |step| step.progress()));
            }
            if !effect.performed(1)? { return Ok(RetainedCloneProgress::default()); }
            self.pending = rows.pop();
        }
        Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: need.copy_bytes, retained_capacity_bytes: effect.actual().unwrap_or(0), ..Default::default() })
    }

    /// 🧾️ Reports when every bounded step is complete and only the candidate snapshot remains.
    pub fn is_ready(&self) -> bool {
        !self.closing && self.reversed && self.draft.is_some() && self.rows.is_none()
            && self.pending.is_none() && self.asset.is_none() && self.close.is_empty()
    }

    /// 📤️ Moves the complete private candidate under the caller’s original grant.
    pub fn take_result(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<(RasterSnapshot, RetainedCloneProgress)>, ValueError> {
        if !self.is_ready() { return Err(invalid("Photoshop snapshot is not ready")); }
        let need = self.next_demand(0)?;
        let grant = effect.grant();
        if grant.maximum_items == 0 || !retained_clone_grant_admits(grant, need) || !effect.performed(1)? {
            return Ok(None);
        }
        Ok(Some((self.draft.take().unwrap(), RetainedCloneProgress { copied_items: 1, copied_bytes: need.copy_bytes, ..Default::default() })))
    }

    /// 🛑️ Keeps the unpublished document, mutations and child owner for authorized retirement.
    pub fn cancel(&mut self) { self.closing = true; }

    /// 🧹️ Checks whether every private owner has been handed off or retired.
    pub fn terminal_is_empty(&self) -> bool {
        self.draft.is_none() && self.rows.is_none() && self.pending.is_none()
            && self.asset.is_none() && self.close.is_empty()
    }

    fn close_pending_demands(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if !self.close.is_empty() { self.close.demands(body) }
        else { self.close.next_owner_demands::<RasterMutation>(self.pending.is_some(), &None, body) }
    }

    /// 📋️ Quotes the next retirement stage for a partial document.
    pub fn close_demands(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if !self.close.is_empty() { return self.close.demands(body); }
        if self.asset.is_some() { return self.close.next_owner_demands::<RasterAssetChild>(true, &None, body); }
        if self.pending.is_some() { return self.close_pending_demands(body); }
        if self.rows.is_some() { return self.close.next_owner_demands::<Vec<RasterMutation>>(true, &None, body); }
        self.close.next_owner_demands::<RasterSnapshot>(self.draft.is_some(), &None, body)
    }

    /// 🧺️ Retires exactly one private owner under the original close effect.
    pub fn close_step(&mut self, body: usize, effect: &mut RetainedAllocationEffect<'_>) -> semio_framework_value::OriginalRetirementPoll {
        if !self.close.is_empty() { return self.close.step_granted(body, effect); }
        let step = if self.asset.is_some() { self.close.begin_granted(&mut self.asset, effect) }
        else if self.pending.is_some() { self.close.begin_granted(&mut self.pending, effect) }
        else if self.rows.is_some() { self.close.begin_granted(&mut self.rows, effect) }
        else { self.close.begin_granted(&mut self.draft, effect) };
        let result = step.result.map(|value| value.unwrap_or(RetainedCloneStep::Progress(Default::default())));
        RetirementPollExit::settle(effect, result.map_err(Into::into))
    }
}
