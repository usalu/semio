//! 🧪️ The page validator keeps and returns the original paid source.
use super::*;
use semio_plugin::artifact_app_laws::OriginalWorkFixture;
use semio_framework_value::{paged::PagedBytes,retirement::controlled::ControlledRetirement};
use semio_plugin::__job::{Generation,OperationId,close_original_source_effect_step};

#[test]
fn actual_paged_source_validates_split_utf8_and_returns_exact_owner(){
 let fixture:serde_json::Value=serde_json::from_str(include_str!("natural-paged-utf8.json")).unwrap();let stock=OriginalWorkFixture::stock();
 for row in fixture.as_array().unwrap(){for width in [1usize,2,256]{
  let hex=row["hex"].as_str().unwrap().as_bytes();let bytes:Vec<u8>=hex.chunks_exact(2).map(|p|u8::from_str_radix(std::str::from_utf8(p).unwrap(),16).unwrap()).collect();
  let pages=PagedBytes::try_from_slice(&bytes).unwrap();let pointer=pages.contiguous_at(0).map(|v|v.as_ptr());let mut source:Option<NaturalFilePagedSource>=Some(ControlledRetirement::new(pages).unwrap_or_else(|_|panic!("original page owner")));
  let mut job=OriginalWorkFixture::hosted(1<<44);let mut reader=None;let mut output=None;
  assert!(!job.turn(Default::default(),|cx|IfcPagedUtf8::admit(&mut source,&mut reader,&mut output,cx)).unwrap());assert!(source.is_some());
  for _ in 0..64{if output.is_some(){break}job.turn(stock,|cx|IfcPagedUtf8::admit(&mut source,&mut reader,&mut output,cx)).unwrap();}
  let mut foreign=OriginalWorkFixture::with_identity(OperationId(992),Generation(19));
  assert!(foreign.turn(stock,|cx|IfcPagedUtf8::admit(&mut source,&mut reader,&mut output,cx)).is_err());
  let mut owner=output.expect("paid original page reader");assert!(source.is_none()&&reader.is_none());
  let before=owner.checked();assert_eq!(job.turn(Default::default(),|cx|owner.advance(width,cx)).unwrap(),PagedUtf8Step::Yield);assert_eq!(owner.checked(),before);
  assert!(foreign.turn(stock,|cx|owner.advance(width,cx)).is_err());foreign.finish();
  if row["id"]=="page-boundary"&&width==256{
   assert_eq!(job.turn(stock,|cx|owner.advance(width,cx)).unwrap(),PagedUtf8Step::Progress);assert_eq!(owner.checked(),0);let page=owner.reader.position();assert!(page>1&&page<=256);
   assert_eq!(job.work_turn(stock,1,|cx|owner.advance(width,cx)).unwrap(),PagedUtf8Step::Progress);assert_eq!(owner.checked(),1);
   assert_eq!(job.turn(stock,|cx|owner.advance(width,cx)).unwrap(),PagedUtf8Step::Progress);assert_eq!(owner.checked(),page);
  }
  let partial=row["id"]=="split-unicode"&&width==1;let mut result=PagedUtf8Step::Yield;
  for _ in 0..10000{result=job.turn(stock,|cx|owner.advance(width,cx)).unwrap();if matches!(result,PagedUtf8Step::Valid|PagedUtf8Step::Invalid)||(partial&&owner.checked()==4){break}}
  if partial {assert_eq!(result,PagedUtf8Step::Progress);}else{assert_eq!(result,if row["valid"].as_bool().unwrap(){PagedUtf8Step::Valid}else{PagedUtf8Step::Invalid},"{} width {width}",row["id"]);}
  job.cancel().cancel();assert_eq!(job.turn(stock,|cx|owner.advance(width,cx)).unwrap(),PagedUtf8Step::Yield);
  for _ in 0..64{if source.is_some(){break}job.turn(stock,|cx|cx.with_original_retirement(|cx|owner.return_source(&mut source,cx))).unwrap();}
  let mut returned=source.expect("exact original pages returned");assert_eq!(returned.original().unwrap().contiguous_at(0).map(|v|v.as_ptr()),pointer);assert_eq!(returned.original().unwrap().iter().collect::<Vec<_>>(),bytes);drop(owner);
  for _ in 0..10000{if returned.terminal_is_empty(){break}job.turn(stock,|cx|cx.with_original_retirement(|cx|{let body=cx.retained_grant().maximum_copy_bytes;let demand=returned.next_demand(body)?;close_original_source_effect_step(cx,demand,|effect|returned.step(body,effect))?;Ok(())})).unwrap();}
  assert!(returned.terminal_is_empty());drop(returned);job.finish();
 }}
}
