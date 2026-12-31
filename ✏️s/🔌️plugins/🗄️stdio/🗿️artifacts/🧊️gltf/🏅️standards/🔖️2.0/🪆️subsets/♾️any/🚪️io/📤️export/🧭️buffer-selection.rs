//! 🧭️ Bounded primary-buffer selection for a retained self-contained GLB export.

use super::{buffer_references, GltfJson, GltfSnapshot, MESHOPT};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetirementDemand, ValueError, retained_clone::{retained_clone_grant_admits, RetainedCloneRef}};
use std::mem::size_of;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase { Required, First, Extensions, Fields, Used, NamesRequired, Select, Ready }

/// 🧭️ Keeps one scalar scan position bound to the exact original snapshot.
pub struct BufferSelection { source: (u64, usize, usize, usize), phase: Phase, at: usize, extension: usize, required: bool, primary: Option<usize> }

impl BufferSelection {
    /// 📥️ Bind a fresh scalar selector to an original snapshot under the caller grant.
    pub fn admit(source: RetainedCloneRef<'_, GltfSnapshot>, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<(Self, RetainedCloneProgress)>, ValueError> {
        let demand = RetirementDemand { copy_bytes: size_of::<Self>(), depth: 1, ..Default::default() };
        if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? == 0 || !effect.performed(1)? { return Ok(None); }
        Ok(Some((Self { source: source.reference_identity(), phase: Phase::Required, at: 0, extension: 0, required: false, primary: None }, RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })))
    }

    pub fn ready(&self) -> bool { self.phase == Phase::Ready }
    pub fn primary(&self) -> Option<usize> { self.primary }

    /// ⏭️ Examines at most one required name, placeholder field, extension name, or candidate.
    pub fn advance(&mut self, source: RetainedCloneRef<'_, GltfSnapshot>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, ValueError> {
        if self.source != source.reference_identity() { return Err(ValueError::invariant("glTF buffer selection source changed")); }
        if self.ready() { return Ok(Default::default()); }
        let demand = RetirementDemand { copy_bytes: size_of::<Self>(), depth: 1, ..Default::default() };
        if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? == 0 || !effect.performed(1)? { return Ok(Default::default()); }
        let snapshot = source.get();
        let document = &snapshot.document;
        match self.phase {
            Phase::Required => match document.extensions_required.get(self.at) {
                Some(name) if name == MESHOPT => { self.required = true; self.phase = Phase::First; },
                Some(_) => self.at += 1,
                None => self.phase = Phase::First,
            },
            Phase::First => {
                let candidate = self.required && document.buffers.first().zip(snapshot.buffers.first()).is_some_and(|(buffer, bytes)| bytes.is_empty() && buffer.uri.is_none());
                self.at = 0;
                self.phase = if candidate { Phase::Extensions } else { Phase::Ready };
            },
            Phase::Extensions => {
                let entries = document.buffers.first().and_then(|buffer| buffer.extensions.as_ref());
                match entries {
                    Some(GltfJson::Object(entries)) => match entries.get(self.extension) {
                        Some((name, GltfJson::Object(_))) if name == MESHOPT => { self.at = 0; self.phase = Phase::Fields; },
                        Some(_) => self.extension += 1,
                        None => self.phase = Phase::Ready,
                    },
                    _ => self.phase = Phase::Ready,
                }
            },
            Phase::Fields => {
                let Some(GltfJson::Object(entries)) = document.buffers[0].extensions.as_ref() else { return Err(ValueError::invariant("glTF placeholder extensions changed")); };
                let Some((_, GltfJson::Object(fields))) = entries.get(self.extension) else { return Err(ValueError::invariant("glTF placeholder fields changed")); };
                match fields.get(self.at) {
                    Some((name, GltfJson::Bool(true))) if name == "fallback" => { self.at = 0; self.phase = Phase::Used; },
                    Some(_) => self.at += 1,
                    None => { self.extension += 1; self.phase = Phase::Extensions; },
                }
            },
            Phase::Used | Phase::NamesRequired => {
                let names = if self.phase == Phase::Used { &document.extensions_used } else { &document.extensions_required };
                match names.get(self.at) {
                    Some(name) if buffer_references(name).is_none() => return Err(ValueError::invariant("cannot remap unknown extension buffer references")),
                    Some(_) => self.at += 1,
                    None if self.phase == Phase::Used => { self.at = 0; self.phase = Phase::NamesRequired; },
                    None => { self.at = 1; self.phase = Phase::Select; },
                }
            },
            Phase::Select => {
                if self.at >= snapshot.buffers.len() || self.at >= document.buffers.len() { return Err(ValueError::invariant("a primary meshopt fallback needs a real GLB buffer")); }
                if !snapshot.buffers[self.at].is_empty() { self.primary = Some(self.at); self.phase = Phase::Ready; } else { self.at += 1; }
            },
            Phase::Ready => unreachable!(),
        }
        Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum PlaceholderPhase { Required, Candidate, Extensions, Fields, Ready }

/// 🪶️ Resolves one buffer's meshopt placeholder status in paid bounded turns.
pub struct PlaceholderSelection { source: (u64, usize, usize, usize), index: usize, phase: PlaceholderPhase, at: usize, extension: usize, required: bool, placeholder: bool }

impl PlaceholderSelection {
    /// 📥️ Bind a scalar placeholder scan to one exact original snapshot and buffer ordinal.
    pub fn admit(source: RetainedCloneRef<'_, GltfSnapshot>, index: usize, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<(Self, RetainedCloneProgress)>, ValueError> {
        let demand = RetirementDemand { copy_bytes: size_of::<Self>(), depth: 1, ..Default::default() };
        if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? == 0 || !effect.performed(1)? { return Ok(None); }
        Ok(Some((Self { source: source.reference_identity(), index, phase: PlaceholderPhase::Required, at: 0, extension: 0, required: false, placeholder: false }, RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })))
    }

    pub fn ready(&self) -> bool { self.phase == PlaceholderPhase::Ready }
    pub fn placeholder(&self) -> Option<bool> { self.ready().then_some(self.placeholder) }

    /// ⏭️ Examines one required name, candidate, extension, or extension-object field.
    pub fn advance(&mut self, source: RetainedCloneRef<'_, GltfSnapshot>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, ValueError> {
        if self.source != source.reference_identity() { return Err(ValueError::invariant("glTF placeholder selection source changed")); }
        if self.ready() { return Ok(Default::default()); }
        let demand = RetirementDemand { copy_bytes: size_of::<Self>(), depth: 1, ..Default::default() };
        if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? == 0 || !effect.performed(1)? { return Ok(Default::default()); }
        let snapshot = source.get();
        let document = &snapshot.document;
        match self.phase {
            PlaceholderPhase::Required => match document.extensions_required.get(self.at) {
                Some(name) if name == MESHOPT => { self.required = true; self.phase = PlaceholderPhase::Candidate; },
                Some(_) => self.at += 1,
                None => self.phase = PlaceholderPhase::Candidate,
            },
            PlaceholderPhase::Candidate => {
                let candidate = self.required && document.buffers.get(self.index).zip(snapshot.buffers.get(self.index)).is_some_and(|(buffer, bytes)| bytes.is_empty() && buffer.uri.is_none());
                self.at = 0;
                self.phase = if candidate { PlaceholderPhase::Extensions } else { PlaceholderPhase::Ready };
            },
            PlaceholderPhase::Extensions => {
                let entries = document.buffers.get(self.index).and_then(|buffer| buffer.extensions.as_ref());
                match entries {
                    Some(GltfJson::Object(entries)) => match entries.get(self.extension) {
                        Some((name, GltfJson::Object(_))) if name == MESHOPT => { self.at = 0; self.phase = PlaceholderPhase::Fields; },
                        Some(_) => self.extension += 1,
                        None => self.phase = PlaceholderPhase::Ready,
                    },
                    _ => self.phase = PlaceholderPhase::Ready,
                }
            },
            PlaceholderPhase::Fields => {
                let Some(GltfJson::Object(entries)) = document.buffers.get(self.index).and_then(|buffer| buffer.extensions.as_ref()) else { return Err(ValueError::invariant("glTF placeholder extensions changed")); };
                let Some((_, GltfJson::Object(fields))) = entries.get(self.extension) else { return Err(ValueError::invariant("glTF placeholder fields changed")); };
                match fields.get(self.at) {
                    Some((name, GltfJson::Bool(true))) if name == "fallback" => { self.placeholder = true; self.phase = PlaceholderPhase::Ready; },
                    Some(_) => self.at += 1,
                    None => { self.extension += 1; self.phase = PlaceholderPhase::Extensions; },
                }
            },
            PlaceholderPhase::Ready => unreachable!(),
        }
        Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })
    }
}
