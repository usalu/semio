from pathlib import Path
import difflib,hashlib
p=Path("✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🕸️model-graph/🎟️original-storeys/🦀️.rs")
before=p.read_text()
addition='''
/// 🪪️ Compares two retained storey ordinals one UTF-8 byte per funded turn.
#[derive(Default)]
pub struct OriginalStoreyOrder {
    source: Option<usize>,
    identity: Option<(u64, u64, usize, usize, Option<u64>, u64, usize)>,
    pair: Option<(usize, usize)>,
    phase: u8,
    byte: usize,
    result: Option<Ordering>,
}

impl OriginalStoreyOrder {
    /// ⏩️ Compares exactly the ordering used by the authored storey stacking.
    pub fn step(&mut self, snapshot: &ModelSnapshot, left: usize, right: usize, cx: &mut StepContext<'_>) -> Result<Option<Ordering>, InferenceWorkFailure> {
        if cx.is_cancelled() { return Err(InferenceError::Cancelled.into()); }
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        let source = std::ptr::from_ref(snapshot) as usize;
        let identity = (cx.operation().0, cx.generation().0, cx.original_source_parent()?.source_identity()?, cx.original_recipient_identity(), cx.original_clock_binding(), cx.original_absolute_deadline_us(), cx.clock_source() as usize);
        if self.identity.is_some_and(|id| id != identity) || self.source.is_some_and(|id| id != source) || self.pair.is_some_and(|pair| pair != (left, right)) {
            return Err(ValueError::invariant("original storey comparison source changed").into());
        }
        let (left_id, left_row) = snapshot.storeys.get_index(left).ok_or_else(|| ValueError::invariant("left storey ordinal missing"))?;
        let (right_id, right_row) = snapshot.storeys.get_index(right).ok_or_else(|| ValueError::invariant("right storey ordinal missing"))?;
        if let Some(result) = self.result { return Ok(Some(result)); }
        if !cx.charge_retained_item(std::mem::size_of::<Self>(), 0, 0)? { return Ok(None); }
        self.source = Some(source);
        self.identity = Some(identity);
        self.pair = Some((left, right));
        if self.phase == 1 {
            let order = (left_row.level < 0).cmp(&(right_row.level < 0)).then_with(|| {
                let level = left_row.level.cmp(&right_row.level);
                if left_row.level < 0 { level.reverse() } else { level }
            });
            if order != Ordering::Equal { self.result = Some(order); return Ok(Some(order)); }
            self.phase = 2;
            return Ok(None);
        }
        let (a, b) = if self.phase == 0 { (left_row.building.as_bytes(), right_row.building.as_bytes()) } else { (left_id.as_bytes(), right_id.as_bytes()) };
        let order = match (a.get(self.byte), b.get(self.byte)) {
            (Some(a), Some(b)) => a.cmp(b),
            (None, None) => Ordering::Equal,
            (None, Some(_)) => Ordering::Less,
            (Some(_), None) => Ordering::Greater,
        };
        if order != Ordering::Equal {
            let order = if self.phase == 2 && left_row.level < 0 { order.reverse() } else { order };
            self.result = Some(order);
            return Ok(Some(order));
        }
        if self.byte < a.len() { self.byte += 1; return Ok(None); }
        if self.phase == 0 { self.phase = 1; self.byte = 0; return Ok(None); }
        self.result = Some(Ordering::Equal);
        Ok(self.result)
    }
}
'''
after=before+addition
patch=''.join(difflib.unified_diff(before.splitlines(True),after.splitlines(True),fromfile='a/'+str(p),tofile='b/'+str(p)))
out=Path(__file__).parent/'🗑️generated'/'ifc-bcf-storey-order-draft.patch'
out.write_text(patch)
print('pre',hashlib.sha256(before.encode()).hexdigest(),'post',hashlib.sha256(after.encode()).hexdigest(),'patch',hashlib.sha256(patch.encode()).hexdigest())

import json
changes={p:after}
new={}
manifest={str(p):{"pre":hashlib.sha256(before.encode()).hexdigest(),"post":hashlib.sha256(after.encode()).hexdigest()}}
(Path(__file__).parent/"🗑️generated"/"ifc-bcf-storey-order-hashes.json").write_text(json.dumps(manifest,ensure_ascii=False))
