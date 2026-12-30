raise SystemExit("Historical one-shot edit already applied; do not rerun.")
from pathlib import Path

p = Path('🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🎛️host/🧬️component-preview/📐️normal-patches/🦀️.rs')
s = p.read_text()
s = s.replace('use semio_framework_value::{RetainedCloneGrant, RetainedCloneProgress};', 'use semio_framework_value::{RetainedAllocationEffect, RetainedCloneGrant, RetainedCloneProgress, RetirementDemand, ValueError, ValueRefusalKind};')
start = s.index('    fn reserve(')
end = s.index('    fn get(&self, index:', start)
s = s[:start] + '''    fn reserve(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        if self.reserved { return Ok(None); }
        let groups = self.maximum.div_ceil(PAGE * PAGE);
        let bytes = groups.checked_mul(std::mem::size_of::<Box<Directory<T>>>()).ok_or_else(|| ValueError::invariant("preview directory capacity overflow"))?;
        let demand = RetirementDemand { capacity_bytes: bytes, depth: 1, ..Default::default() };
        if !pay(effect, demand)? { return Ok(Some(RetainedCloneProgress::default())); }
        if bytes != 0 {
            if effect.actual().is_some() { return Err(ValueError::invariant("preview allocation marker occupied")); }
            *effect.actual() = Some(0);
        }
        self.directories.try_reserve_exact(groups).map_err(|_| ValueError::literal(ValueRefusalKind::AllocationFailed, "preview directory reservation failed"))?;
        let actual = self.directories.capacity() * std::mem::size_of::<Box<Directory<T>>>();
        if bytes != 0 { *effect.actual() = Some(actual); }
        self.reserved = true;
        let progress = RetainedCloneProgress { copied_items: 1, retained_capacity_bytes: actual, ..Default::default() };
        if actual > effect.grant().maximum_capacity_bytes { return Err(ValueError::invariant("preview allocator exceeded capacity grant").with_retained_progress(progress)); }
        Ok(Some(progress))
    }
    fn extend(&mut self, items: &[T], effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, ValueError> {
        if self.count >= self.maximum || items.is_empty() { return Err(ValueError::invariant("preview page capacity exceeded")); }
        let group = self.count / (PAGE * PAGE);let page = (self.count / PAGE) % PAGE;
        if group == self.directories.len() {
            let bytes = std::mem::size_of::<Directory<T>>();
            if !pay(effect, RetirementDemand { capacity_bytes: bytes, depth: 1, ..Default::default() })? { return Ok(RetainedCloneProgress::default()); }
            self.directories.push(allocate(std::array::from_fn(|_| None), effect)?);
            return Ok(RetainedCloneProgress { copied_items: 1, retained_capacity_bytes: bytes, ..Default::default() });
        }
        if self.directories[group][page].is_none() {
            let bytes = std::mem::size_of::<[T; PAGE]>();
            if !pay(effect, RetirementDemand { capacity_bytes: bytes, depth: 1, ..Default::default() })? { return Ok(RetainedCloneProgress::default()); }
            self.directories[group][page] = Some(allocate([T::default(); PAGE], effect)?);
            return Ok(RetainedCloneProgress { copied_items: 1, retained_capacity_bytes: bytes, ..Default::default() });
        }
        let item_bytes = std::mem::size_of::<T>();
        let count = items.len().min(PAGE - self.count % PAGE).min(self.maximum - self.count).min(effect.grant().maximum_copy_bytes / item_bytes);
        if count == 0 { return Ok(RetainedCloneProgress::default()); }
        let bytes = count * item_bytes;
        if !pay(effect, RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() })? { return Ok(RetainedCloneProgress::default()); }
        let offset = self.count % PAGE;
        self.directories[group][page].as_mut().unwrap()[offset..offset + count].copy_from_slice(&items[..count]);
        self.count += count;
        Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })
    }
''' + s[end:]
start = s.index('    fn close_step(&mut self, grant:')
end = s.index('    fn capacity_demand(&self)', start)
s = s[:start] + '''    fn close_step(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, ValueError> {
        if let Some(directory) = self.directories.last_mut() {
            if let Some(page) = directory.iter().rposition(Option::is_some) {
                let bytes = std::mem::size_of::<[T; PAGE]>();
                if !pay(effect, RetirementDemand { release_bytes: bytes, depth: 1, ..Default::default() })? { return Ok(RetainedCloneProgress::default()); }
                drop(directory[page].take());self.count = self.count.min(((self.directories.len() - 1) * PAGE + page) * PAGE);
                return Ok(RetainedCloneProgress { copied_items: 1, released_bytes: bytes, ..Default::default() });
            }
            let bytes = std::mem::size_of::<Directory<T>>();
            if !pay(effect, RetirementDemand { release_bytes: bytes, depth: 1, ..Default::default() })? { return Ok(RetainedCloneProgress::default()); }
            drop(self.directories.pop());
            return Ok(RetainedCloneProgress { copied_items: 1, released_bytes: bytes, ..Default::default() });
        }
        let bytes = self.directories.capacity() * std::mem::size_of::<Box<Directory<T>>>();
        if !pay(effect, RetirementDemand { release_bytes: bytes, depth: 1, ..Default::default() })? { return Ok(RetainedCloneProgress::default()); }
        self.directories = Vec::new();self.reserved = false;
        Ok(RetainedCloneProgress { copied_items: 1, released_bytes: bytes, ..Default::default() })
    }
''' + s[end:]
pos = s.index('/// 🧾️ A sorted packed')
s = s[:pos] + '''fn pay(effect: &mut RetainedAllocationEffect<'_>, demand: RetirementDemand) -> Result<bool, ValueError> {
    if !effect.funds(demand, 1)? { return Ok(false); }
    if !effect.performed(1)? { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "preview page exceeded original work")); }
    Ok(true)
}

fn allocate<T>(value: T, effect: &mut RetainedAllocationEffect<'_>) -> Result<Box<T>, ValueError> {
    if effect.actual().is_some() { return Err(ValueError::invariant("preview allocation marker occupied")); }
    let layout = std::alloc::Layout::new::<T>();
    *effect.actual() = Some(0);
    let pointer = std::ptr::NonNull::new(unsafe { std::alloc::alloc(layout) }.cast::<T>()).ok_or_else(|| ValueError::literal(ValueRefusalKind::AllocationFailed, "preview page allocation failed"))?;
    *effect.actual() = Some(layout.size());
    unsafe { pointer.as_ptr().write(value); Ok(Box::from_raw(pointer.as_ptr())) }
}

/// ⚠️ Preserves either a mesh fault or the original allocation-effect refusal.
pub enum WorldComponentPreviewMeshError { Mesh(Mesh3dFault), Funding(ValueError) }
impl From<Mesh3dFault> for WorldComponentPreviewMeshError { fn from(value: Mesh3dFault) -> Self { Self::Mesh(value) } }
impl From<ValueError> for WorldComponentPreviewMeshError { fn from(value: ValueError) -> Self { Self::Funding(value) } }

''' + s[pos:]
s = s.replace('selection_revision: u64, grant: RetainedCloneGrant) -> Result<WorldComponentPreviewMeshStep, Mesh3dFault> {\n        if self.selection_revision != selection_revision { return Err(Mesh3dFault::Stale); }', 'selection_revision: u64, effect: &mut RetainedAllocationEffect<\'_>) -> Result<WorldComponentPreviewMeshStep, WorldComponentPreviewMeshError> {\n        if self.selection_revision != selection_revision { return Err(Mesh3dFault::Stale.into()); }\n        let grant = effect.grant();')
s = s.replace('.reserve(grant)?', '.reserve(effect)?').replace('.extend(&[Vertex::default()], grant)?', '.extend(&[Vertex::default()], effect)?').replace('.extend(&batch[..count], grant)?', '.extend(&batch[..count], effect)?')
s = s.replace('_ => return Err(Mesh3dFault::Order),\n        }\n        Ok(WorldComponentPreviewMeshStep { complete: self.phase == Phase::Ready', '_ => return Err(Mesh3dFault::Order.into()),\n        }\n        Ok(WorldComponentPreviewMeshStep { complete: self.phase == Phase::Ready')
s = s.replace('pub fn close_step(&mut self, grant: RetainedCloneGrant) -> WorldComponentPreviewMeshStep {', 'pub fn close_step(&mut self, effect: &mut RetainedAllocationEffect<\'_>) -> Result<WorldComponentPreviewMeshStep, ValueError> {')
s = s.replace('self.faces.close_step(grant)', 'self.faces.close_step(effect)?').replace('self.affected.close_step(grant)', 'self.affected.close_step(effect)?').replace('self.vertices.close_step(grant)', 'self.vertices.close_step(effect)?')
s = s.replace('        WorldComponentPreviewMeshStep { complete: self.faces.empty() && self.affected.empty() && self.vertices.empty(), advanced: progress.copied_items != 0, work: u64::from(progress.copied_items != 0), progress }', '        Ok(WorldComponentPreviewMeshStep { complete: self.faces.empty() && self.affected.empty() && self.vertices.empty(), advanced: progress.copied_items != 0, work: u64::from(progress.copied_items != 0), progress })')
s = s[:s.index('#[cfg(test)]\nmod tests {')] + '''#[cfg(test)]
mod tests {
    use super::*;
    use semio_framework_job::{close_original_retained_effect_step, Generation, OperationId, OriginalJobFixtureCaller};
    use semio_framework_value::RetainedCloneStep;

    fn clock() -> Option<u64> { Some(1) }
    fn grant() -> RetainedCloneGrant { RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 4096, maximum_capacity_bytes: 4096, maximum_release_bytes: 4096, maximum_depth: 1 } }
    fn turn(caller: &mut OriginalJobFixtureCaller, grant: RetainedCloneGrant, demand: RetirementDemand, operation: impl FnOnce(&mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, ValueError>) -> RetainedCloneProgress {
        caller.turn(grant, |context| {
            let mut progress = RetainedCloneProgress::default();
            close_original_retained_effect_step(context, demand, |effect| {
                progress = operation(effect)?;
                Ok::<_, ValueError>(RetainedCloneStep::Progress(progress))
            })?;
            Ok(progress)
        }).unwrap()
    }
    fn caller() -> OriginalJobFixtureCaller { OriginalJobFixtureCaller::admit(OperationId(91), Generation(1), grant(), clock, 1000, 100000) }
    fn finish(caller: &mut OriginalJobFixtureCaller) { for _ in 0..4096 { if caller.terminal_is_empty() { return; } caller.retire_step(grant()).unwrap(); } panic!("fixture caller did not retire"); }

    #[test]
    fn fixed_pages_preserve_ownership_under_denied_birth_and_retirement() {
        let mut caller = caller();
        let mut values = Pages::<u32>::new(4200);
        let capacity = values.capacity_demand();
        let demand = RetirementDemand { capacity_bytes: capacity, depth: 1, ..Default::default() };
        let denied = RetainedCloneGrant { maximum_capacity_bytes: capacity - 1, ..grant() };
        assert_eq!(turn(&mut caller, denied, demand, |effect| Ok(values.reserve(effect)?.unwrap())), RetainedCloneProgress::default());
        assert!(!values.reserved);
        turn(&mut caller, grant(), demand, |effect| Ok(values.reserve(effect)?.unwrap()));
        for value in 0..4100 {
            while values.count == value {
                let demand = RetirementDemand { capacity_bytes: values.capacity_demand(), copy_bytes: 4, depth: 1, ..Default::default() };
                assert_ne!(turn(&mut caller, grant(), demand, |effect| values.extend(&[value as u32], effect)), RetainedCloneProgress::default());
            }
        }
        assert_eq!(values.directories.len(), 2);
        for index in 0..4100 { assert_eq!(values.get(index), Some(&(index as u32))); }
        let bytes = values.release_demand();
        let demand = RetirementDemand { release_bytes: bytes, depth: 1, ..Default::default() };
        let denied = RetainedCloneGrant { maximum_release_bytes: bytes - 1, ..grant() };
        assert_eq!(turn(&mut caller, denied, demand, |effect| values.close_step(effect)), RetainedCloneProgress::default());
        assert_eq!(values.get(4099), Some(&4099));
        while !values.empty() {
            let demand = RetirementDemand { release_bytes: values.release_demand(), depth: 1, ..Default::default() };
            assert_ne!(turn(&mut caller, grant(), demand, |effect| values.close_step(effect)), RetainedCloneProgress::default());
        }
        finish(&mut caller);
    }

    #[test]
    fn maximum_mesh_directories_fit_a_four_kibibyte_turn() {
        let owner_bytes = 16 * 1024 * 1024usize;
        let vertices = Pages::<Vertex>::new(owner_bytes / 24);
        let faces = Pages::<[u32; 3]>::new(owner_bytes / 12);
        assert!(vertices.capacity_demand() <= 4096 && faces.capacity_demand() <= 4096);
        assert!(std::mem::size_of::<[Vertex; PAGE]>() <= 4096);
        assert!(std::mem::size_of::<[[u32; 3]; PAGE]>() <= 4096);
    }
}
'''
p.write_text(s)
