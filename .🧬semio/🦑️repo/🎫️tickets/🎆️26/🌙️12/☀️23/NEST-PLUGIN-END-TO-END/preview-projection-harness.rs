#![allow(private_interfaces)]
use std::collections::{BTreeMap,BTreeSet};
#[derive(Clone,Debug,PartialEq,Eq,PartialOrd,Ord)] struct Nest2dInstanceKey{part_id:String,copy:u32}
#[derive(Clone,Debug,PartialEq)] struct Nest2dPlacement{part_id:String,copy:u32,stock_id:String,stock_copy:u32,pinned:bool}
impl Nest2dPlacement{fn key(&self)->Nest2dInstanceKey{Nest2dInstanceKey{part_id:self.part_id.clone(),copy:self.copy}}}
#[derive(Clone)] struct Part{id:String,quantity:u32} #[derive(Clone)] struct Stock{id:String,quantity:u32} #[derive(Clone,Default)] struct Rules{linear:Option<Linear>} #[derive(Clone)] struct Linear{curve:Vec<[f64;2]>}
#[derive(Clone)] struct Nest2dSnapshot{parts:Vec<Part>,stock:Vec<Stock>,placements:Vec<Nest2dPlacement>,rules:Rules}
#[derive(Debug)] struct Sheet{stock:usize,copy:u32} struct Projection{fit:f64,sheets:Vec<Sheet>}
fn layout_sheets(_:&Nest2dSnapshot,keys:impl IntoIterator<Item=(usize,u32)>)->Vec<Sheet>{keys.into_iter().map(|(stock,copy)|Sheet{stock,copy}).collect()}
fn sheets(doc:&Nest2dSnapshot)->Vec<Sheet>{layout_sheets(doc,sheet_keys(doc))} fn fit_sheets(s:&[Sheet])->f64{1.0/s.len() as f64} fn project_linear(_:&[[f64;2]])->Projection{Projection{fit:1.0,sheets:vec![]}}
pub fn with_preview<'a>(document: &'a Nest2dSnapshot, preview: &[Nest2dPlacement], held: &BTreeSet<Nest2dInstanceKey>) -> std::borrow::Cow<'a, Nest2dSnapshot> {
    if preview.is_empty() {
        return std::borrow::Cow::Borrowed(document);
    }
    let parts: BTreeMap<_, _> = document.parts.iter().map(|row| (row.id.as_str(), row.quantity)).collect();
    let stock: BTreeMap<_, _> = document.stock.iter().map(|row| (row.id.as_str(), row.quantity)).collect();
    let mut positions: BTreeMap<_, _> = document.placements.iter().enumerate().map(|(index, row)| ((row.part_id.as_str(), row.copy), index)).collect();
    let mut displayed = document.clone();
    for row in preview {
        let id = (row.part_id.as_str(), row.copy);
        if !parts.get(id.0).is_some_and(|quantity| id.1 < *quantity) ||
            !stock.get(row.stock_id.as_str()).is_some_and(|quantity| row.stock_copy < *quantity) {
            continue;
        }
        if let Some(&index) = positions.get(&id) {
            if !held.contains(&row.key()) && !displayed.placements[index].pinned {
                displayed.placements[index] = Nest2dPlacement { pinned: false, ..row.clone() };
            }
        } else {
            positions.insert(id, displayed.placements.len());
            displayed.placements.push(Nest2dPlacement { pinned: false, ..row.clone() });
        }
    }
    std::borrow::Cow::Owned(displayed)
}
fn sheet_keys(document: &Nest2dSnapshot) -> impl Iterator<Item = (usize, u32)> + '_ {
    let stock: BTreeMap<_, _> = document.stock.iter().enumerate().map(|(index, row)| (row.id.as_str(), (index, row.quantity))).collect();
    let mut keys: BTreeSet<_> = (0..document.stock.len()).map(|index| (index, 0)).collect();
    keys.extend(document.placements.iter().filter_map(|row| {
        let &(index, quantity) = stock.get(row.stock_id.as_str())?;
        (row.stock_copy < quantity).then_some((index, row.stock_copy))
    }));
    keys.into_iter()
}
fn project_with_held(document: &Nest2dSnapshot, preview: &[Nest2dPlacement], held: &BTreeSet<Nest2dInstanceKey>) -> Projection {
    if let Some(linear) = &document.rules.linear {
        return project_linear(&linear.curve);
    }
    if preview.is_empty() {
        let sheets = sheets(document);
        return Projection { fit: fit_sheets(&sheets), sheets };
    }
    let displayed = with_preview(document, preview, held);
    project_displayed(document, &displayed)
}
fn project_displayed(document: &Nest2dSnapshot, displayed: &Nest2dSnapshot) -> Projection {
    let committed: Vec<_> = sheet_keys(document).collect();
    let present: BTreeSet<_> = committed.iter().copied().collect();
    let stock_by_id: BTreeMap<_, _> = document.stock.iter().enumerate().map(|(index, row)| (row.id.as_str(), (index, row.quantity))).collect();
    let parts: BTreeMap<_, _> = document.parts.iter().map(|row| (row.id.as_str(), row.quantity)).collect();
    let extra: BTreeSet<_> = displayed.placements.iter().filter_map(|row| {
        let &(stock, quantity) = stock_by_id.get(row.stock_id.as_str())?;
        let &part_quantity = parts.get(row.part_id.as_str())?;
        let key = (stock, row.stock_copy);
        (row.copy < part_quantity && row.stock_copy < quantity && !present.contains(&key)).then_some(key)
    }).collect();
    let sheets = layout_sheets(document, committed.into_iter().chain(extra));
    Projection { fit: fit_sheets(&sheets), sheets }
}
fn main(){let doc=Nest2dSnapshot{parts:vec![Part{id:"a".into(),quantity:3}],stock:vec![Stock{id:"board".into(),quantity:2}],placements:vec![Nest2dPlacement{part_id:"a".into(),copy:0,stock_id:"board".into(),stock_copy:0,pinned:false},Nest2dPlacement{part_id:"a".into(),copy:1,stock_id:"board".into(),stock_copy:0,pinned:true}],rules:Rules::default()};let mut pinned=doc.placements[1].clone();pinned.stock_copy=1;let p=project_with_held(&doc,&[pinned],&BTreeSet::new());assert_eq!(p.sheets.iter().map(|s|s.copy).collect::<Vec<_>>(),vec![0]);assert_eq!(p.fit,1.0);let mut held=doc.placements[0].clone();held.stock_copy=1;let keys=[held.key()].into_iter().collect();assert_eq!(project_with_held(&doc,&[held.clone()],&keys).sheets.len(),1);held.copy=2;let keys=[held.key()].into_iter().collect();let p=project_with_held(&doc,&[held],&keys);assert_eq!(p.sheets.iter().map(|s|s.copy).collect::<Vec<_>>(),vec![0,1]);assert_eq!(p.sheets[1].stock,0);println!("projection: pinned, held and held preview-only candidates passed");}
