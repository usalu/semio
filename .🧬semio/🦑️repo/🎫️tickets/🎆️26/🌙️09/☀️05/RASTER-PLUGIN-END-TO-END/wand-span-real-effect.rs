//! \u{1f9ea}\uFE0F Runs the staged writer through the real original retained-effect work lender.
pub fn real_effect_probe(){
 use semio_framework_pixels::{BlockingTurns,EffectTurns};
 use semio_framework_value::{RetainedCloneGrant,RetainedCloneStep,RetainedWorkPoll,retirement::controlled::ControlledRetirement};
 let full=RetainedCloneGrant{maximum_items:64,maximum_copy_bytes:32768,maximum_capacity_bytes:1_048_576,maximum_release_bytes:1_048_576,maximum_depth:64};
 let scan=RetainedCloneGrant{maximum_copy_bytes:4096,..full};
 let mut turns=BlockingTurns::new(254);
 let (allocation,witness)=semio_framework_trace::observe_heap_allocations_on_this_thread(||std::hint::black_box(vec![0u8;37]));assert!(witness.requested_bytes>=37);drop(allocation);
 let row=[1u8,1,0];let mut branch=SelectionSpanWriter::new(1,row.len()).unwrap();
 let birth=size_of::<Option<RasterSelectionSpan>>()+size_of::<usize>();let short=RetainedCloneGrant{maximum_copy_bytes:birth-1,..full};
 let (_,receipt)=turns.turn(short,|effect|branch.advance(&row,effect,&mut||true)).unwrap().unwrap();assert_eq!(receipt,RetainedCloneProgress::default());assert_eq!(branch.cursor,0);
 let exact=RetainedCloneGrant{maximum_copy_bytes:birth,..full};let (_,receipt)=turns.turn(exact,|effect|branch.advance(&row,effect,&mut||true)).unwrap().unwrap();assert_eq!((branch.cursor,receipt.copied_bytes),(1,birth));
 let extend=size_of::<u32>()+size_of::<usize>();let short=RetainedCloneGrant{maximum_copy_bytes:extend-1,..full};let (_,receipt)=turns.turn(short,|effect|branch.advance(&row,effect,&mut||true)).unwrap().unwrap();assert_eq!(receipt,RetainedCloneProgress::default());assert_eq!(branch.cursor,1);
 let exact=RetainedCloneGrant{maximum_copy_bytes:extend,..full};let (_,receipt)=turns.turn(exact,|effect|branch.advance(&row,effect,&mut||true)).unwrap().unwrap();assert_eq!((branch.cursor,receipt.copied_bytes),(2,extend));
 let exact=RetainedCloneGrant{maximum_copy_bytes:size_of::<bool>(),..full};let (_,receipt)=turns.turn(exact,|effect|branch.advance(&row,effect,&mut||true)).unwrap().unwrap();assert_eq!((branch.cursor,receipt.copied_bytes,branch.complete_span),(2,size_of::<bool>(),true));
 for _ in 0..10000{if branch.empty(){break}if let RetainedWorkPoll::Complete(turn)=turns.turn(full,|effect|branch.close_step(32768,effect)).unwrap(){assert!(turn.result.unwrap().progress().fits(full));}}assert!(branch.empty());
 let zeros=[0u8;254];let mut scan_writer=SelectionSpanWriter::new(0,zeros.len()).unwrap();
 let scalar=size_of::<usize>();let short=RetainedCloneGrant{maximum_copy_bytes:scalar-1,..scan};
 let ((done,receipt),heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||turns.turn(short,|effect|scan_writer.advance(&zeros,effect,&mut||true)).unwrap().unwrap());
 assert!(!done);assert_eq!(receipt,RetainedCloneProgress::default());assert_eq!(scan_writer.cursor,0);assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));
 let exact=RetainedCloneGrant{maximum_copy_bytes:scalar,..scan};let ((done,receipt),heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||turns.turn(exact,|effect|scan_writer.advance(&zeros,effect,&mut||true)).unwrap().unwrap());
 assert!(!done);assert_eq!((scan_writer.cursor,receipt.copied_bytes),(1,scalar));assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));
 let mut checks=0;let ((done,receipt),heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||turns.turn(scan,|effect|scan_writer.advance(&zeros,effect,&mut||{checks+=1;checks<=3})).unwrap().unwrap());
 assert!(!done);assert_eq!((scan_writer.cursor,receipt.copied_bytes),(4,3*scalar));assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));
 let ((done,receipt),performed)=turns.turn(scan,|effect|{let result=scan_writer.advance(&zeros,effect,&mut||true).unwrap();(result,effect.performed_work())}).unwrap();
 assert!(!done);assert_eq!((scan_writer.cursor,performed,receipt.copied_bytes),(254,250,250*size_of::<usize>()));
 for _ in 0..10000{if scan_writer.empty(){break}if let RetainedWorkPoll::Complete(turn)=turns.turn(full,|effect|scan_writer.close_step(32768,effect)).unwrap(){assert!(turn.result.unwrap().progress().fits(full));}}assert!(scan_writer.empty());
 let coverage=[0u8,0,255,255,255,0,0,23,23,0];
 let mut writer=SelectionSpanWriter::new(2,coverage.len()).unwrap();
 let denied=RetainedCloneGrant{maximum_copy_bytes:0,..full};
 let before=(writer.cursor,writer.pending.is_some(),writer.complete_span);
 let (done,receipt)=turns.turn(denied,|effect|writer.advance(&coverage,effect,&mut||true)).unwrap().unwrap();
 assert!(!done);assert_eq!(receipt,RetainedCloneProgress::default());assert_eq!(before,(writer.cursor,writer.pending.is_some(),writer.complete_span));
 let (done,receipt)=turns.turn(full,|effect|writer.advance(&coverage,effect,&mut||false)).unwrap().unwrap();
 assert!(!done);assert_eq!(receipt,RetainedCloneProgress::default());assert_eq!(before,(writer.cursor,writer.pending.is_some(),writer.complete_span));
 for _ in 0..10000 {let (done,receipt)=turns.turn(full,|effect|writer.advance(&coverage,effect,&mut||true)).unwrap().unwrap();assert!(receipt.fits(full));if done{break;}}
 let spans=writer.take().expect("funded span result");let actual:Vec<_>=spans.iter().map(|span|(span.start,span.length,span.coverage)).collect();assert_eq!(actual,vec![(2,3,255),(7,2,23)]);
 let mut owner=ControlledRetirement::retain(spans);for _ in 0..10000{if owner.terminal_is_empty(){break}if let RetainedWorkPoll::Complete(turn)=turns.turn(full,|effect|owner.step(4096,effect)).unwrap(){let step=turn.result.unwrap();assert!(step.progress().fits(full));}}assert!(owner.terminal_is_empty());
 for _ in 0..10000{if writer.empty(){break}match turns.turn(full,|effect|writer.close_step(32768,effect)).unwrap(){RetainedWorkPoll::Complete(turn)=>{let step=turn.result.unwrap();match step{RetainedCloneStep::Progress(p)|RetainedCloneStep::Complete(p)=>assert!(p.fits(full))}},RetainedWorkPoll::Pending {..}=>{}}}assert!(writer.empty());
 println!("Actual original effect writer emitted exact spans and closed");
}
