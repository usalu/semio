#![allow(dead_code)]
struct Row{id:String,quantity:u32} struct Element{part_id:String,copy:u32} struct Plan{elements:Vec<Element>} struct Rules{linear:Option<Plan>} struct Nest2dSnapshot{stock:Vec<Row>,parts:Vec<Row>,rules:Rules}
mod operations{pub struct Key{pub part_id:String,pub copy:u32}pub fn parse_instance(s:&str)->Option<Key>{let (part,copy)=s.rsplit_once('#')?;Some(Key{part_id:part.into(),copy:copy.parse().ok()?})}}
fn selection_step(document: &Nest2dSnapshot, selection: &[String], forward: bool) -> Option<String> {
    if let Some(plan) = &document.rules.linear {
        let ids: Vec<_> = std::iter::once("linear:target".to_string()).chain(plan.elements.iter().map(|row| format!("linear:{}#{}", row.part_id, row.copy))).collect();
        let current = ids.iter().position(|id| selection.contains(id));
        return Some(ids[match current { Some(index) if forward => (index + 1) % ids.len(), Some(index) => (index + ids.len() - 1) % ids.len(), None if forward => 0, None => ids.len() - 1 }].clone());
    }
    let first = || document.stock.first().map(|row| format!("stock:{}", row.id)).or_else(|| document.parts.first().map(|row| format!("{}#0", row.id)));
    let last = || document.parts.last().map(|row| format!("{}#{}", row.id, row.quantity - 1)).or_else(|| document.stock.last().map(|row| format!("stock:{}", row.id)));
    for id in selection {
        if let Some(stock) = id.strip_prefix("stock:") {
            if let Some(index) = document.stock.iter().position(|row| row.id == stock) {
                return if forward { document.stock.get(index + 1).map(|row| format!("stock:{}", row.id)).or_else(|| document.parts.first().map(|row| format!("{}#0", row.id))).or_else(first) } else { index.checked_sub(1).map(|previous| format!("stock:{}", document.stock[previous].id)).or_else(last) };
            }
        }
        if let Some(key) = operations::parse_instance(id) {
            if let Some(index) = document.parts.iter().position(|row| row.id == key.part_id && key.copy < row.quantity) {
                let part = &document.parts[index];
                return if forward { if key.copy + 1 < part.quantity { Some(format!("{}#{}", part.id, key.copy + 1)) } else { document.parts.get(index + 1).map(|row| format!("{}#0", row.id)).or_else(first) } } else if key.copy > 0 { Some(format!("{}#{}", part.id, key.copy - 1)) } else { index.checked_sub(1).map(|previous| { let row = &document.parts[previous]; format!("{}#{}", row.id, row.quantity - 1) }).or_else(|| document.stock.last().map(|row| format!("stock:{}", row.id))).or_else(last) };
            }
        }
    }
    if forward { first() } else { last() }
}
fn main(){let mut d=Nest2dSnapshot{stock:vec![Row{id:"board".into(),quantity:1}],parts:vec![Row{id:"a".into(),quantity:3},Row{id:"b".into(),quantity:1}],rules:Rules{linear:None}};let p=["stock:board","a#0","a#1","a#2","b#0"];for i in 0..p.len(){assert_eq!(selection_step(&d,&[p[i].into()],true).unwrap(),p[(i+1)%p.len()]);assert_eq!(selection_step(&d,&[p[i].into()],false).unwrap(),p[(i+p.len()-1)%p.len()]);}d.rules.linear=Some(Plan{elements:vec![Element{part_id:"beam".into(),copy:0},Element{part_id:"beam".into(),copy:1}]});let p=["linear:target","linear:beam#0","linear:beam#1"];for i in 0..p.len(){assert_eq!(selection_step(&d,&[p[i].into()],true).unwrap(),p[(i+1)%p.len()]);assert_eq!(selection_step(&d,&[p[i].into()],false).unwrap(),p[(i+p.len()-1)%p.len()]);}println!("keyboard selection: planar stock, waiting copies and linear target cycle passed");}
