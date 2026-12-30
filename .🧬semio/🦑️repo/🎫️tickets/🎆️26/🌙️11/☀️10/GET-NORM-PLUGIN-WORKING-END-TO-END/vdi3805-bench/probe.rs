use semio_s_artifact_norm_vdi3805_model::*;use semio_s_artifact_norm_vdi3805_inferences::*;
fn show(n:&str,d:&Vdi3805Snapshot){let r=evaluate(d);println!("{n}: {} checks, failing {:?}",r.checks.len(),r.failing().map(|c|c.id.clone()).collect::<Vec<_>>());for c in &r.checks{if ["reserved","historical","mandatory","kvsMatch","edition_profile",".sync.","retired"].iter().any(|k|c.id.contains(k)){println!("   {} {:?}",c.id,c.status)}}}
fn main(){
 println!("default-arm sheets by status: {:?}",SHEET_ENTRIES.iter().filter(|e|![2,3,4,5,6,7,8,9,10,16,17,18,19,20,21,22,23,24,26,27,28,29,32,33,34,35,36,37,38,40,41,42,43,53,60,61,62,63,64,65,66,100].contains(&e.id.0)).filter(|e|!matches!(e.status,SchemaStatus::Reserved)).map(|e|(e.id.0,e.status)).collect::<Vec<_>>());
 let mut d=conforming_blatt_dataset(7);d.catalog.products[0].sheet=SheetId(15);show("fan on reserved 15",&d);println!("   part_15 {:?}",part_15::check(&d).status);
 let mut d=conforming_blatt_dataset(7);d.catalog.products[0].sheet=SheetId(12);show("fan on historical 12, strict off",&d);
 let mut d=conforming_blatt_dataset(7);d.catalog.products[0].sheet=SheetId(1);show("fan on sheet 1",&d);
 let mut d=conforming_blatt_dataset(7);d.catalog.products[0].sheet=SheetId(150);show("fan on sheet 150",&d);
 let mut d=conforming_valve_dataset();if let SheetAttributes::ValveHeating(a)=&mut d.catalog.products[0].configuration.attributes{a.kvs_m3_s=0.0025;}show("kvs doubled",&d);
 let mut c=d.curves.get("curve-kvs").unwrap().clone();c.id="curve-1".into();d.curves.cold_remove("curve-kvs");d.curves.cold_insert("curve-1".into(),c);for p in d.catalog.products.iter_mut(){for r in p.configuration.function_refs.iter_mut(){if r=="curve-kvs"{*r="curve-1".into()}}}show("kvs doubled, curve renamed curve-1",&d);
 let mut e=conforming_blatt_dataset(4);println!("pump refs {:?} {:?}",e.catalog.products[0].configuration.function_refs,match &e.catalog.products[0].configuration.attributes{SheetAttributes::PumpHeating(a)=>a.qh_curve_ref.clone(),_=>None});
}
