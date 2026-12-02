"""🧩 Stage budgeted pending records at both vocabulary and array-group seams."""
from pathlib import Path
import runpy
import sys
ticket=Path(__file__).resolve().parent
prior=ticket/"stage-xlsx-overlap-record.py"
args=sys.argv
try:
    sys.argv=[str(prior)]
    overlap=runpy.run_path(str(prior))["source"]
finally:
    sys.argv=args

def once(text,old,new):
    assert text.count(old)==1,old[:120]
    return text.replace(old,new,1)

assert overlap.count("    fn compare(")==1
start=overlap.index("    fn compare(")
end=overlap.index("    /// 🚦 Indicates whether the pending tree",start)
overlap=overlap[:start]+overlap[end:]
start=overlap.index("    /// 📥️ Records one validated rectangle after its storage has been admitted.")
end=overlap.index("    /// 📍 Reports whether a budgeted pending record",start)
overlap=overlap[:start]+overlap[end:]
old="""    fn insert(sweep: &mut ArrayOverlapSweep, bounds: [u32; 4]) -> bool {
        while let Some(demand) = sweep.next_storage() {
            let quote = sweep.storage_demand(demand);
            let effects = sweep.reserve(demand).unwrap();
            assert_eq!(quote.copy_bytes, effects.copy_bytes);
            assert_eq!(quote.release_bytes, effects.release_bytes);
            assert!(effects.capacity_bytes >= quote.capacity_bytes);
        }
        sweep.record(bounds).unwrap()
    }"""
new="""    fn insert(sweep: &mut ArrayOverlapSweep, bounds: [u32; 4]) -> bool {
        loop {
            let (work, status) = sweep.record_step(bounds, 1);
            assert!(work.total() <= 1);
            match status {
                OverlapRecordStatus::Progress => {}
                OverlapRecordStatus::NeedStorage(demand) => {
                    let quote = sweep.storage_demand(demand);
                    let effects = sweep.reserve(demand).unwrap();
                    assert_eq!(quote.copy_bytes, effects.copy_bytes);
                    assert_eq!(quote.release_bytes, effects.release_bytes);
                    assert!(effects.capacity_bytes >= quote.capacity_bytes);
                }
                OverlapRecordStatus::Inserted => return true,
                OverlapRecordStatus::Duplicate => return false,
                other => panic!("unexpected record status: {other:?}"),
            }
        }
    }"""
overlap=once(overlap,old,new)
overlap=once(overlap,'        assert_eq!(sweep.record([1, 0, 1, 0]), None);','        assert!(matches!(sweep.record_step([1, 0, 1, 0], 2).1, OverlapRecordStatus::NeedStorage(_)));')
overlap=once(overlap,'        assert_eq!(sweep.record([1, 0, 1, 0]), Some(false));','        assert!(!insert(&mut sweep, [1, 0, 1, 0]));')
group_path=next(Path.cwd().glob("✏️s/**/📕️xlsx/**/💡️inferences/🧭️cell-address/🧮️array-groups/🦀️.rs"))
group=group_path.read_text()
group=once(group,"rectangle_overlap::{ArrayOverlapSweep, OverlapStatus};","rectangle_overlap::{ArrayOverlapSweep, OverlapRecordStatus, OverlapStatus};")
old="""            if let Some(demand) = self.overlap.next_storage() { return Ok((0, S::NeedStorage(demand))); }
            let recorded = self.overlap.record(bounds).ok_or("array overlap storage was not admitted")?;
            self.candidate = None;"""
new="""            let (receipt, status) = self.overlap.record_step(bounds, maximum_work);
            let work = receipt.total();
            let recorded = match status {
                OverlapRecordStatus::Progress => return Ok((work, S::Progress)),
                OverlapRecordStatus::NeedBudget => return Ok((work, S::NeedBudget(1))),
                OverlapRecordStatus::NeedStorage(demand) => return Ok((work, S::NeedStorage(demand))),
                OverlapRecordStatus::Inserted => true,
                OverlapRecordStatus::Duplicate => false,
                OverlapRecordStatus::Busy | OverlapRecordStatus::Mismatch => return Err("array overlap record state changed".into()),
            };
            self.candidate = None;"""
group=once(group,old,new)
group=once(group,"""            return Ok((1, S::Progress));
        }
        let dispatch""","""            return Ok((work, S::Progress));
        }
        let dispatch""")
if len(sys.argv)>1:
    dest=Path(sys.argv[1])
    dest.mkdir(parents=True,exist_ok=True)
    (dest/"overlap.rs").write_text(overlap)
    (dest/"array-groups.rs").write_text(group)
else: print("unique bounded record integration anchors verified")
