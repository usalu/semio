import {writeFileSync,mkdirSync} from "node:fs";
import {createHash} from "node:crypto";
const base=import.meta.dir+"/🗑️generated/bim-build-1407";
const stage="house-ifc-paid-append-row-growth-1411-delta";
const g=import.meta.dir+"/🗑️generated/"+stage;
const h=b=>createHash("sha256").update(b).digest("hex");
const inventory=await Bun.file(base+"/inventory.json").json();
const [path,live,old]=inventory.find(x=>x[0].includes("🔒️append-graph/"));
if(old!=="268cbc709d17054486945f2434b8210c79357564661cf740c0b8c87584b13641")throw Error("unbound source preimage");
let s=await Bun.file(base+"/objects/"+old).text();
if(h(s)!==old)throw Error("unbound source object");
function replace(a,b){
 if(s.split(a).length!==2)throw Error("splice "+a);
 s=s.replace(a,()=>b);
}
replace("Part21Builder, Part21Document, Part21Header", "Part21Builder, Part21Document, Part21Header, Part21Instance");
const marker="/// 🔒️ Owns the builder while exposing only immutable rows and append operations.";
replace(marker,"fn next_row_capacity(length: usize, capacity: usize, awarded_slots: usize) -> Option<usize> {\n    let required = length.checked_add(1)?;\n    if required <= capacity {\n        return Some(required);\n    }\n    let preferred = capacity.saturating_add((capacity / 2).max(16));\n    Some(preferred.min(awarded_slots).max(required))\n}\n\n"+marker);
replace(`        let target = self.inner.instances.len().checked_add(1).ok_or_else(|| ValueError::invariant("issued IFC row extent overflow"))?;
        if !cx.charge_work_unit() { return Ok(false); }
        let mut ledger = semio_framework_value_retained_work::RetainedWorkLedger::new(cx.retained_grant());`,`        if !cx.charge_work_unit() { return Ok(false); }
        let grant = cx.retained_grant();
        let width = std::mem::size_of::<Part21Instance>();
        let awarded_slots = grant.maximum_capacity_bytes.min(isize::MAX as usize) / width;
        let target = next_row_capacity(self.inner.instances.len(), self.inner.instances.capacity(), awarded_slots)
            .ok_or_else(|| ValueError::invariant("issued IFC row extent overflow"))?;
        let mut ledger = semio_framework_value_retained_work::RetainedWorkLedger::new(grant);`);
replace("    use super::{try_seal, AtomicU64, Ordering};",`    use super::{next_row_capacity, try_seal, AtomicU64, Ordering};

    #[test]
    fn reserve_target_grows_within_the_original_capacity_award() {
        for (len, cap, award, want) in [
            (0, 0, 64, 16), (0, 0, 1, 1), (64, 64, 128, 96), (64, 64, 80, 80),
            (64, 64, 65, 65), (64, 64, 64, 65), (60, 64, 128, 61),
        ] {
            assert_eq!(next_row_capacity(len, cap, award), Some(want));
        }
        assert_eq!(next_row_capacity(usize::MAX, usize::MAX, usize::MAX), None);
    }`);
const hash=h(s);
mkdirSync(g+"/objects",{recursive:true});
writeFileSync(g+"/objects/"+hash,s,{flag:"wx"});
const manifest=JSON.stringify([[path,live,old,hash]]);
writeFileSync(g+"/updates.json",manifest,{flag:"wx"});
console.log(JSON.stringify({stage,manifest:h(manifest),hash}));