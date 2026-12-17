"""🛟 Fund and settle a bounded child retirement using its original Source hold."""
from hashlib import sha256
from pathlib import Path
from zipfile import ZipFile, ZipInfo, ZIP_DEFLATED
import json

ticket=Path(__file__).resolve().parent
generated=ticket/'🗑️generated'
parent=generated/'wgpu-mounted-canvas-funded-batch-candidate-dec13.zip'
parent_sha=sha256(parent.read_bytes()).hexdigest()
assert parent_sha=='8f73ab8b57bce11d328f0897a970510d4902b6cedb19bb51065aa98b6587093a'
prefix='🧰️framework/🔨️modules/🧵️job/⏱️context/'
paths=[prefix+s for s in ('🦀️.rs','🪟️facade/🦀️.rs','🛟️retirement-reserve/🦀️.rs')]
with ZipFile(parent) as archive:
    manifest=json.loads(archive.read('stage.json'))
    original={path:archive.read('tree/'+path).decode() for path in paths}

def replace(s,before,after):
    assert s.count(before)==1, before
    return s.replace(before,after,1)

out={path:s.replace('OriginalCancelledSourceReserve','OriginalSourceRetirementReserve') for path,s in original.items()}
context=paths[-1]
s=out[context]
s=replace(s,'//! 🛟 Protects Source lifetime stock until its genuine cancelled Source enters retirement.',
    '//! 🛟 Protects Source lifetime stock for a genuine original retirement owner.')
s=replace(s,'/// 🛟 Owns a prepaid hold in the same fixed slot until cancelled Source retirement.',
    '/// 🛟 Owns prepaid retirement stock until the original owner closes or its Source cancels.')
s=replace(s,'cancelled Source retirement reserve changed issuer or slot','Source retirement reserve changed issuer or slot')
s=replace(s,'pub fn reserve_cancelled_source_retirement(','pub fn reserve_original_source_retirement(')
s=replace(s,'    observed: bool,\n}', '''    observed: bool,
    action: Option<ReservedRetirementAction>,
    complete: bool,
}''')
s=replace(s,'            floor, floor_work, control, receipt: None, observed: false,','''            floor, floor_work, control, receipt: None, observed: false,
            action: None, complete: false,''')
anchor='        let (destination, extent) = slot_identity(slot);\n        let Some(reserve) = slot.as_mut() else { return Ok(true); };'
start=s.index(anchor,s.index('pub fn release_cancelled_source_retirement'))
end=s.index('        self.return_budget_ref().ok_or_else(bad_source)?.get()',start)
s=s[:start]+'''        let Some(reserve) = slot.as_ref() else { return Ok(true); };
        reserve.validate(self)?;
        if !self.original_retirement_active()
            || !self.original_source_parent()?.cancellation()?.is_cancelled_now()
            || reserve.action.is_some()
        {
            return Ok(false);
        }
        self.return_retirement_reserve(slot)
    }

    fn return_retirement_reserve(
        &mut self, slot: &mut Option<OriginalSourceRetirementReserve>,
    ) -> Result<bool, OriginalTurnFailure> {
        let (destination, extent) = slot_identity(slot);
        let reserve = slot.as_mut().ok_or_else(bad_source)?;
'''+s[end:]
old='''                let actual = amounts(reserve.control, 1)?;
                let unused = amounts(floor_progress(reserve.floor), reserve.floor_work)?;
                reserve.receipt = self.return_budget_mut().ok_or_else(bad_source)?.get_mut()
                    .settle_stock(&mut reserve.claim, actual, unused)?;'''
new='''                let budget = self.return_budget_mut().ok_or_else(bad_source)?.get_mut();
                let (held, redeemed, _) = budget.stock_receipts(&reserve.claim)?;
                let actual = plus(redeemed, amounts(reserve.control, 1)?)?;
                let unused = minus(held, actual)?;
                reserve.receipt = budget.settle_stock(&mut reserve.claim, actual, unused)?;'''
s=replace(s,old,new)
out[context]=s+'\n'+(ticket/'original-source-reserved-actions-dec13.rs').read_text()
name='wgpu-canvas-source-reserved-actions-v2-dec13'
stage=dict(version=1,id=name,lane='agent',parent=dict(name=parent.name,sha256=parent_sha),
    bases={path:manifest['bases'][path] for path in paths},
    dependencies={path:sha256(data.encode()).hexdigest() for path,data in original.items()},
    requires=['prove normal retirement from held stock and qualify the actual mounted painter before wiring'])
output=generated/(name+'.zip')
with ZipFile(output,'x') as archive:
    files={'stage.json':json.dumps(stage,ensure_ascii=False,sort_keys=True).encode(),
        **{'tree/'+path:data.encode() for path,data in out.items()}}
    for key,value in sorted(files.items()):
        archive.writestr(ZipInfo(key),value,compress_type=ZIP_DEFLATED)
print(output.name,sha256(output.read_bytes()).hexdigest())
