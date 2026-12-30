use std::collections::{BTreeMap,BTreeSet};
#[derive(Clone)] struct Item{id:String,quantity:u32}
#[derive(Clone)] struct Nest2dPlacement{part_id:String,copy:u32,stock_id:String,stock_copy:u32,pinned:bool}
struct Nest2dSnapshot{parts:Vec<Item>,stock:Vec<Item>,placements:Vec<Nest2dPlacement>}
struct Inventory<'a>{manual:BTreeSet<&'a str>,occupied:BTreeSet<(&'a str,u32)>,placed:BTreeMap<&'a str,usize>,used:BTreeMap<&'a str,usize>}
fn project<'a>(document: &'a Nest2dSnapshot, preview: &'a [Nest2dPlacement]) -> Inventory<'a> {
    let parts: BTreeMap<_, _> = document.parts.iter().map(|row| (row.id.as_str(), row.quantity)).collect();
    let stock: BTreeMap<_, _> = document.stock.iter().map(|row| (row.id.as_str(), row.quantity)).collect();
    let pinned: BTreeSet<_> = document.placements.iter().filter(|row| row.pinned).map(|row| (row.part_id.as_str(), row.copy)).collect();
    let mut visible = BTreeMap::new();
    for row in &document.placements {
        visible.insert((row.part_id.as_str(), row.copy), row);
    }
    for row in preview {
        let part_exists = parts.get(row.part_id.as_str()).is_some_and(|quantity| row.copy < *quantity);
        let stock_exists = stock.get(row.stock_id.as_str()).is_some_and(|quantity| row.stock_copy < *quantity);
        if part_exists && stock_exists && !pinned.contains(&(row.part_id.as_str(), row.copy)) {
            visible.insert((row.part_id.as_str(), row.copy), row);
        }
    }
    let mut placed = BTreeMap::new();
    let mut sheets = BTreeSet::new();
    for row in visible.values() {
        *placed.entry(row.part_id.as_str()).or_insert(0) += 1;
        sheets.insert((row.stock_id.as_str(), row.stock_copy));
    }
    let mut used = BTreeMap::new();
    for (id, _) in sheets {
        *used.entry(id).or_insert(0) += 1;
    }
    let occupied = visible.keys().copied().collect();
    let manual = parts.iter().filter(|(id, quantity)| placed.get(*id).copied().unwrap_or_default() < **quantity as usize).map(|(&id, _)| id).collect();
    Inventory { manual, occupied, placed, used }
}
fn main(){let pinned=Nest2dPlacement{part_id:"beam".into(),copy:0,stock_id:"left".into(),stock_copy:0,pinned:true};let doc=Nest2dSnapshot{parts:vec![Item{id:"beam".into(),quantity:2}],stock:vec![Item{id:"left".into(),quantity:1},Item{id:"right".into(),quantity:1}],placements:vec![pinned.clone()]};let mut stale=pinned.clone();stale.stock_id="right".into();let mut placed=stale.clone();placed.copy=1;placed.pinned=false;let preview=vec![stale.clone(),placed];let full=project(&doc,&preview);assert!(!full.manual.contains("beam"));assert_eq!(full.occupied.len(),2);assert_eq!(full.used.get("left"),Some(&1));assert_eq!(full.used.get("right"),Some(&1));let preview=vec![stale];let waiting=project(&doc,&preview);assert!(waiting.manual.contains("beam"));assert!(waiting.used.get("right").is_none());println!("live inventory: pinned preview ignored and waiting availability passed");}
