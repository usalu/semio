use semio_os_spr::{HistoryLog,HistoryComposition,HistoryShape,HistoryFoldJobStep};
use semio_framework_value::{ErasedSnapshotRetirement,RetainedCloneGrant};
fn main(){
 let history=HistoryLog{doc_id:"fixture-model-member".into(),schema:"stdio.semio.model".into(),composition:Some(HistoryComposition{owner:Some(("semio://cad-parent".into(),"model".into(),"model-child".into())),dialect:Some(("stdio.semio".into(),"v1".into(),"model".into()))}),..Default::default()};
 let mut job=HistoryLog::fold_job(std::sync::Arc::new(history),HistoryShape::Document);
 let broad=std::env::var_os("FOLD_BROAD").is_some();let items=if std::env::var_os("FOLD_MULTI").is_some(){8}else{1};let grant=RetainedCloneGrant{maximum_items:items,maximum_copy_bytes:if broad{1<<20}else{556},maximum_capacity_bytes:if broad{16<<20}else{544},maximum_release_bytes:1<<20,maximum_depth:if broad{63}else{3}};
 let mut completed=false;let mut last=String::new();
 for turn in 0..10000 {let body=if broad{1<<20}else{556};let quote=job.next_step_grant(items,body).unwrap();let issued=if std::env::var_os("FOLD_USE_REPORTED_DEMAND").is_some(){quote}else{grant};match job.step(issued,body,&mut||false).unwrap(){HistoryFoldJobStep::Pending{completed,progress,..}=>last=format!("turn={turn} completed={completed} quote={quote:?} receipt={progress:?}"),HistoryFoldJobStep::Ready{value:(fold,transitions,order,conflicts),..}=>{assert!(fold.applied.is_empty()&&fold.redo.is_empty()&&transitions.is_empty()&&order.is_empty()&&conflicts.is_empty());println!("ready turn={turn}");completed=true;break},HistoryFoldJobStep::Rejected{..}=>panic!("fold refusal {:?}",job.rejection())}}
 if !completed {println!("pending: {last}");job.request_cancel();for _ in 0..10000{if job.terminal_is_empty(){break}let g=job.next_step_grant(1,1<<20).unwrap();let(turn,_)=semio_framework_value::AuthoringWallet::new(g,1<<20).run_settled(g,1<<20,|e|job.close_step(g.maximum_copy_bytes,e)).unwrap().unwrap();turn.result.unwrap();}assert!(job.terminal_is_empty());std::process::exit(1)}
 assert!(job.terminal_is_empty());
}
