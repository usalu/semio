//! 📥️ Exact funded source selections for one borrowed Pack Body turn.
use super::*;
use std::cell::{Cell, RefCell};

#[derive(Clone, Copy)]
struct Selection { path: [usize; 64], depth: usize, key: Option<usize> }

struct Plan { entries: [Option<Selection>; 4], length: usize }
impl Plan {
    fn new() -> Self { Self { entries: [None; 4], length: 0 } }
    fn add(&mut self, path: [usize; 64], depth: usize, key: Option<usize>) -> Result<(), ValueError> {
        let slot = self.entries.get_mut(self.length).ok_or_else(|| invalid("Pack Body source plan exceeds bounded selections"))?;
        *slot = Some(Selection { path, depth, key }); self.length += 1; Ok(())
    }
    fn work(&self, source: &dyn FieldProjectionSource) -> Result<u64, ValueError> {
        let mut work = 0u64;
        for entry in self.entries[..self.length].iter().flatten() {
            let path = &entry.path[..entry.depth];
            let next = match entry.key { Some(index) => source.projection_key_work_demand(path, index)?, None => source.projection_work_demand(path)? };
            work = work.checked_add(next).ok_or_else(|| invalid("Pack Body source Work demand overflow"))?;
        }
        Ok(work)
    }
}

struct Prepared<'a> {
    plan: Plan,
    next: Cell<usize>,
    views: RefCell<[Option<V<'a>>; 4]>,
    keys: RefCell<[Option<TextReadView<'a>>; 4]>,
}
impl FieldProjectionSource for Prepared<'_> {
    fn projection_view(&self, path: &[usize]) -> Result<V<'_>, ValueError> {
        let index = self.next.get();
        let entry = self.plan.entries.get(index).and_then(|entry| *entry).ok_or_else(|| invalid("Pack Body used an unplanned view"))?;
        if entry.key.is_some() || &entry.path[..entry.depth] != path { return Err(invalid("Pack Body view differs from prepared path")); }
        let view = self.views.borrow_mut()[index].take().ok_or_else(|| invalid("Pack Body view already consumed"))?;
        self.next.set(index + 1); Ok(view)
    }
    fn projection_key_view(&self, path: &[usize], key: usize) -> Result<TextReadView<'_>, ValueError> {
        let index = self.next.get();
        let entry = self.plan.entries.get(index).and_then(|entry| *entry).ok_or_else(|| invalid("Pack Body used an unplanned key"))?;
        if entry.key != Some(key) || &entry.path[..entry.depth] != path { return Err(invalid("Pack Body key differs from prepared path")); }
        let view = self.keys.borrow_mut()[index].take().ok_or_else(|| invalid("Pack Body key already consumed"))?;
        self.next.set(index + 1); Ok(view)
    }
}

impl BorrowedProjectedPackCursor {
    fn body_plan(&self) -> Result<Plan, ValueError> {
        let frame = self.frames[self.depth];
        let mut plan = Plan::new();
        plan.add(self.path, self.depth, None)?;
        let mut child = |index: usize| -> Result<(), ValueError> {
            let mut path = self.path; path[self.depth] = index; plan.add(path, self.depth + 1, None)
        };
        match frame.phase {
            1 if frame.index < frame.record.ok_or_else(|| invalid("Pack record schema disappeared"))?.fields.len() => child(frame.index)?,
            2 if frame.ordinal != frame.count => {
                let fields = frame.record.ok_or_else(|| invalid("Pack record schema disappeared"))?.fields;
                if let Some(field) = fields.get(frame.index) { let id = u32::from(field.id); if (frame.ordinal == 0 || id > frame.previous) && id < frame.candidate { child(frame.index)?; } }
            },
            4 if frame.index < frame.length => child(frame.index)?,
            5 if frame.index != frame.length && frame.packed != 0 => child(frame.index)?,
            30 if frame.index < frame.length => child(frame.index)?,
            31 if frame.ordinal != frame.candidate as usize && frame.index != frame.length => child(frame.index)?,
            40 => { child(6)?; child(7)?; },
            41 => { child(frame.offset + 1)?; child(frame.offset + 2)?; child(frame.offset)?; },
            42 if frame.index != frame.offset + 3 => child(frame.index)?,
            44 if frame.flags & 4 != 0 => { child(6)?; child(7)?; },
            45 if frame.index != 8 => child(frame.index)?,
            _ => {}
        }
        drop(child);
        if matches!(frame.phase, 12 | 14 | 17) && frame.index < frame.length || frame.phase == 18 {
            if self.depth + 2 >= 64 || self.depth + 2 > self.maximum_source_depth { return Err(ValueError::literal(ValueRefusalKind::DepthLimit, "Pack Table exceeds caller logical source depth")); }
            let mut path = self.path; path[self.depth] = frame.index; plan.add(path, self.depth + 1, None)?; path[self.depth + 1] = frame.offset; plan.add(path, self.depth + 2, None)?;
        }
        if frame.phase == 51 {
            let Some(B::Statements(variants)) = frame.shape else { return Err(invalid("Pack statements lost variant authority")); };
            if variants.get(frame.count).is_none() { return Err(invalid("Pack statement keyword lacks authored variant")); }
        }
        let mut key = |index: usize| plan.add(self.path, self.depth, Some(index));
        match frame.phase {
            21 if frame.index != frame.length => key(frame.index)?,
            22 => key(frame.index)?,
            32 => { key(frame.index)?; key(frame.previous as usize)?; },
            33 if frame.offset != usize::MAX => { key(frame.index)?; key(frame.offset)?; },
            34 | 35 => key(frame.offset)?,
            50 if frame.index != frame.length && frame.count != self.symbols.len() - frame.rank => key(frame.index)?,
            51 => key(frame.index)?,
            _ => {}
        }
        drop(key);
        let middle = match frame.phase {
            7 if frame.index != self.symbols.len() - frame.rank => Some((frame.index + self.symbols.len() - frame.rank) / 2),
            18 if frame.count != self.symbols.len() - frame.rank => Some((frame.count + self.symbols.len() - frame.rank) / 2),
            34 if frame.count != self.symbols.len() - frame.rank => Some((frame.count + self.symbols.len() - frame.rank) / 2),
            50 if frame.index != frame.length && frame.count != self.symbols.len() - frame.rank => Some((frame.count + self.symbols.len() - frame.rank) / 2),
            _ => None,
        };
        if let Some(middle) = middle {
            let slot = *self.order.get(middle).ok_or_else(|| invalid("Pack Body lost ordered symbol"))?;
            let symbol = self.symbols.get(slot as usize).ok_or_else(|| invalid("Pack Body lost symbol source"))?;
            plan.add(symbol.path, symbol.depth, symbol.key)?;
        }
        Ok(plan)
    }

    pub(super) fn body_work_demand(&self, source: &dyn FieldProjectionSource) -> Result<u64, ValueError> { self.body_plan()?.work(source) }

    pub(super) fn body_funded(&mut self, source: &dyn FieldProjectionSource, output: &mut [u8], maximum: usize, copy: usize, progress: &mut RetainedCloneProgress, effect: &mut RetainedAllocationEffect<'_>) -> Result<BorrowedProjectedPackProgress, ValueError> {
        let plan = self.body_plan()?;
        let work = plan.work(source)?.checked_add(1).ok_or_else(|| invalid("Pack Body Work demand overflow"))?;
        if effect.remaining_work_units()? < work { return Ok(Default::default()); }
        let views: RefCell<[Option<V<'_>>; 4]> = RefCell::new(std::array::from_fn(|_| None));
        let keys: RefCell<[Option<TextReadView<'_>>; 4]> = RefCell::new(std::array::from_fn(|_| None));
        let frame = self.frames[self.depth];
        for index in 0..plan.length {
            let entry = plan.entries[index].ok_or_else(|| invalid("Pack Body lost planned selection"))?;
            let path = &entry.path[..entry.depth];
            let quote = match entry.key { Some(key) => source.projection_key_work_demand(path, key)?, None => source.projection_work_demand(path)? };
            let before = effect.performed_work();
            if let Some(key) = entry.key {
                let value = source.projection_key_view_funded(path, key, effect)?;
                let spent = effect.performed_work() - before;
                if spent > u128::from(quote) || value.is_none() && spent != 0 { return Err(invalid("Pack Body key exceeded its Work quote")); }
                let Some(value) = value else { return Ok(Default::default()); }; keys.borrow_mut()[index] = Some(value);
            } else {
                let value = source.projection_view_funded(path, effect)?;
                let spent = effect.performed_work() - before;
                if spent > u128::from(quote) || value.is_none() && spent != 0 { return Err(invalid("Pack Body view exceeded its Work quote")); }
                let Some(value) = value else { return Ok(Default::default()); };
                if index == 0 && matches!(frame.phase, 1 | 2) {
                    let V::Record(ids) = &value else { return Err(invalid("Pack record changed shape")); };
                    let fields = frame.record.ok_or_else(|| invalid("Pack record schema disappeared"))?.fields;
                    if ids.len() != fields.len() || frame.phase == 2 && frame.ordinal != frame.count && frame.index < ids.len() && ids[frame.index] != fields[frame.index].id { return Err(invalid("Pack source field ordinal changed declared identity")); }
                }
                if index == 0 && frame.phase == 7 && !matches!(&value, V::Text(_) | V::IntrinsicText(_) | V::TextSource(_) | V::IntrinsicTextSource(_)) { return Err(invalid("Pack text source changed shape")); }
                if index == 2 && frame.phase == 18 && !matches!(&value, V::Text(_) | V::IntrinsicText(_) | V::TextSource(_) | V::IntrinsicTextSource(_)) { return Err(invalid("Pack Table text source changed shape")); }
                if index == 1 && (matches!(frame.phase, 12 | 14 | 17) && frame.index < frame.length || frame.phase == 18) {
                    let V::Record(ids) = &value else { return Err(invalid("Pack Table row changed declared Record shape")); };
                    let fields = frame.record.ok_or_else(|| invalid("Pack Table lost declared columns"))?.fields;
                    if ids.len() != fields.len() || ids.get(frame.offset).copied() != fields.get(frame.offset).map(|field| field.id) { return Err(invalid("Pack Table column ordinal changed declared identity")); }
                }
                views.borrow_mut()[index] = Some(value);
            }
        }
        if !effect.performed(1)? { return Err(invalid("prepared Pack Body lost its Work")); }
        progress.copied_items = 1;
        let prepared = Prepared { plan, next: Cell::new(0), views, keys };
        let result = self.body(&prepared, output, maximum, copy, progress)?;
        if prepared.next.get() != prepared.plan.length { return Err(invalid("Pack Body did not consume its prepared selections")); }
        Ok(result)
    }
}
