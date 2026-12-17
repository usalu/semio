use canvas_raster_source_sort::{CanvasRasterSort,CanvasRasterSortStep};
use semio_framework_job::{Generation,OperationId,OriginalJobFixtureCaller,RetainedCloneGrant,receive_original_retained_work};
use semio_framework_value::{RetainedCloneStep,RetainedWorkOutcome,ValueError};
const STOCK:RetainedCloneGrant=RetainedCloneGrant{maximum_items:1<<20,maximum_copy_bytes:1<<24,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:128};
fn drive(keys:&[&str],expected:&[&str],duplicate:bool){
 let mut values:Vec<_>=keys.iter().map(|s|(s.to_string(),format!("url:{s}"))).collect();let mut sort=CanvasRasterSort::new(values.len());
 let mut job=OriginalJobFixtureCaller::admit(OperationId(91),Generation(9),STOCK,||Some(0),u64::MAX,1<<22);
 let mut terminal=None;for _ in 0..100_000{let step=job.turn(STOCK,|cx|{let(result,work)=cx.with_original_effect(STOCK,|_,effect|sort.step(&mut values,effect))?.unwrap();let (step,progress)=result?;assert!(work<=64);receive_original_retained_work::<ValueError>(cx,RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(progress)),work})?;Ok(step)}).unwrap();match step{CanvasRasterSortStep::Pending=>{},CanvasRasterSortStep::Complete=>{terminal=Some(false);break},CanvasRasterSortStep::Duplicate=>{terminal=Some(true);break}}}assert_eq!(terminal,Some(duplicate));assert_eq!(values.iter().map(|p|p.0.as_str()).collect::<Vec<_>>(),expected);for (key,value) in &values{assert_eq!(value,&format!("url:{key}"));}job.retire(STOCK);
}
#[test] fn neutral_order_and_duplicate_cases(){for &(keys,expected,duplicate) in CASES{drive(keys,expected,duplicate)}}
#[test] fn long_shared_prefix_is_sliced(){let prefix="a".repeat(4096);let keys=vec![format!("{prefix}z"),format!("{prefix}a"),format!("{prefix}m")];let source:Vec<_>=keys.iter().map(String::as_str).collect();let expected=[source[1],source[2],source[0]];drive(&source,&expected,false)}
#[test] fn reverse_512_keys_finish_with_bounded_turns(){let keys:Vec<_>=(0..512).rev().map(|n|format!("key-{n:04}")).collect();let source:Vec<_>=keys.iter().map(String::as_str).collect();let mut expected=source.clone();expected.sort();drive(&source,&expected,false)}
