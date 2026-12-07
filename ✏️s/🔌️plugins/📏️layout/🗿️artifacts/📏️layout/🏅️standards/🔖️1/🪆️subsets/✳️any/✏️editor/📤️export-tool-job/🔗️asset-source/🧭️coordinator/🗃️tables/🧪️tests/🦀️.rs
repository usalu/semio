//! 🧪️ Original Source grants own both table allocations and every retirement step.
use super::*;
use semio_framework_job::OriginalJobFixtureCaller;
use semio_framework_value::RetainedCloneGrant;

fn stock() -> RetainedCloneGrant { RetainedCloneGrant { maximum_items: 4096, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 64 } }
fn new_caller(id: u64) -> OriginalJobFixtureCaller { let mut value=OriginalJobFixtureCaller::admit(OperationId(id),Generation(1),stock(),semio_framework_job::default_now_us,u64::MAX,1<<20);value.retain_dispatch().unwrap();value }
fn quoted(demand: RetirementDemand) -> RetainedCloneGrant { RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth } }

#[test]
fn paid_table_birth_and_close_preserve_original_source() {
    let fixture:serde_json::Value=serde_json::from_str(include_str!("🔣️.json")).unwrap();assert_eq!(fixture["slots"],3);assert_eq!(fixture["maximumSlots"],MAX_LAYOUT_EXPORT_LINKS);assert!(PackageAssetTables::<513>::new().is_err());
    let mut caller=new_caller(4101);caller.audit_heap();let mut tables=PackageAssetTables::<3>::new().unwrap();
    assert!(!caller.bare_turn(quoted(tables.demand().unwrap()),|cx|cx.with_original_work_loan(1,u64::MAX,|same|tables.advance(same))).unwrap());
    let demand=tables.demand().unwrap();assert!(demand.capacity_bytes>0);
    let denied=RetainedCloneGrant{maximum_capacity_bytes:0,..quoted(demand)};assert!(!caller.bare_turn(denied,|cx|tables.advance(cx)).unwrap());assert!(!tables.ready());
    let mut allocated=0;for _ in 0..64 { if tables.ready(){break;} let g=quoted(tables.demand().unwrap());caller.bare_turn(g,|cx|cx.with_original_work_loan(1,u64::MAX,|same|tables.advance(same))).unwrap();allocated+=caller.receipt().retained_capacity_bytes; }
    assert!(tables.ready());assert_eq!(allocated,size_of::<[Option<usize>;3]>()+size_of::<[Option<AssetEntry>;3]>());
    caller.turn(stock(),|cx|{let(links,entries)=tables.tables_mut(cx)?;assert_eq!(links.len(),fixture["expectedLinkSlots"].as_u64().unwrap()as usize);assert_eq!(entries.len(),fixture["expectedEntrySlots"].as_u64().unwrap()as usize);assert!(links.iter().all(Option::is_none));assert!(entries.iter().all(Option::is_none));Ok(())}).unwrap();
    let mut foreign=new_caller(4101);assert!(foreign.turn(stock(),|cx|tables.advance(cx)).is_err());foreign.retire(stock());
    let mut released=0;for _ in 0..64 {if tables.terminal_is_empty(){break;}let g=quoted(tables.close_demand().unwrap());caller.retirement_turn(g,|cx|cx.with_original_work_loan(1,u64::MAX,|same|tables.close(same))).unwrap();released+=caller.receipt().released_bytes;}
    assert!(tables.terminal_is_empty());assert_eq!(released,allocated);drop(tables);caller.retire(stock());
}

#[test]
fn cancelled_partial_table_releases_its_original_allocation() {
    let mut caller=new_caller(4102);caller.audit_heap();let mut tables=PackageAssetTables::<3>::new().unwrap();
    for _ in 0..3 { caller.turn(stock(),|cx|tables.advance(cx)).unwrap(); }
    assert!(tables.links.reserved());assert!(!tables.ready());caller.cancel().cancel_now();
    for _ in 0..64 {if tables.terminal_is_empty(){break;}let g=quoted(tables.close_demand().unwrap());caller.retirement_turn(g,|cx|cx.with_original_work_loan(1,u64::MAX,|same|tables.close(same))).unwrap();}
    assert!(tables.terminal_is_empty());drop(tables);caller.retire(stock());
}
