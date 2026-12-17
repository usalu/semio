use bridge::{CanvasBorrowedRecordGrammar, CanvasRecordGrammarStep};
use canvas_record_cursor::{CanvasRecordCursor, CanvasRecordLayout, CanvasRecordStep};
use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller, RetainedCloneGrant, receive_original_retained_work};
use semio_framework_value::{RetainedCloneStep, RetainedWorkOutcome, ValueError};
use semio_framework_value_native_owned::native_decoding::NativeDecodeControl;

const STOCK:RetainedCloneGrant=RetainedCloneGrant{maximum_items:1<<20,maximum_copy_bytes:1<<26,maximum_capacity_bytes:1<<26,maximum_release_bytes:1<<26,maximum_depth:128};
fn caller()->OriginalJobFixtureCaller{OriginalJobFixtureCaller::admit(OperationId(91),Generation(9),STOCK,||Some(0),u64::MAX,1<<22)}
fn retire<T:semio_framework_value::retirement::RetireOwned>(job:&mut OriginalJobFixtureCaller,mut owner:semio_framework_value::retirement::controlled::ControlledRetirement<T>){
    use semio_framework_value::{RetainedWorkPoll,retirement::controlled::ControlledRetirement};
    for _ in 0..100000 {if owner.terminal_is_empty(){return} job.turn(STOCK,|cx|{let Some((poll,_))=cx.with_original_effect(STOCK,|_,effect|owner.step(1024,effect))? else{return Ok(())};if let RetainedWorkPoll::Complete(turn)=poll{receive_original_retained_work(cx,turn)?;} Ok(())}).unwrap();}
    panic!("retirement stalled")
}

#[test]
fn borrowed_records_reach_strict_parser_and_keep_partial_owner() {
    let key="x".repeat(2048); let large=format!("{{\"tree\":{}\"{}\"{}}}","[".repeat(20),"y".repeat(2048),"]".repeat(20));
    let cases=vec![("{\"id\":\"a\",\"x\":[1,true,null]}".to_string(),true,0),("{\"escaped\":\"\\u00e4\"}".to_string(),true,0),("{\"a\":1,\"a\":2}".to_string(),false,0),("{\"a\":}".to_string(),false,0),("{\"a\":01}".to_string(),false,0),("{\"a\":\"\\q\"}".to_string(),false,0),(format!("{{\"{key}\":1,\"{key}\":2}}"),false,0),(large,true,128)];
    for (input,valid,cancel_after) in cases {
        let mut job=caller();let mut scan=CanvasRecordCursor::new(CanvasRecordLayout::SnapshotPage,7,input.len(),128);
        let span=loop {let step=job.turn(STOCK,|cx|{let Some((result,work))=cx.with_original_effect(STOCK,|_,effect|scan.step(7,input.as_bytes(),effect))? else{return Ok(CanvasRecordStep::Pending)};let (step,receipt)=result?;receive_original_retained_work::<ValueError>(cx,RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(receipt)),work})?;Ok(step)}).unwrap();if let CanvasRecordStep::Record(span)=step {break span}}
        ;let mut grammar=job.turn(STOCK,|cx|{let Some((result,work))=cx.with_original_effect(STOCK,|_,effect|CanvasBorrowedRecordGrammar::begin(span,effect))? else{panic!()};let (grammar,receipt)=result?.unwrap();receive_original_retained_work::<ValueError>(cx,RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(receipt)),work})?;Ok(grammar)}).unwrap();
        let mut accept=|_|true;let mut control=NativeDecodeControl::new(STOCK.maximum_capacity_bytes,&mut accept);
        job.turn(STOCK,|cx|{let Some((result,work))=cx.with_original_effect(STOCK,|_,effect|grammar.step(8,input.as_bytes(),3,&mut control,effect))? else{panic!()};let (step,receipt)=result?;assert!(matches!(step,CanvasRecordGrammarStep::ChangedSource));assert_eq!(work,0);assert_eq!(receipt,Default::default());Ok(())}).unwrap();
        let mut turns=0;let terminal=loop{if cancel_after>0&&turns==cancel_after{break None}turns+=1;let step=job.turn(STOCK,|cx|{let Some((result,work))=cx.with_original_effect(STOCK,|_,effect|grammar.step(7,input.as_bytes(),3,&mut control,effect))? else{panic!()};let (step,receipt)=result?;receive_original_retained_work::<ValueError>(cx,RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(receipt)),work})?;Ok(step)}).unwrap();match step{CanvasRecordGrammarStep::Pending=>{},CanvasRecordGrammarStep::Value=>break Some(true),CanvasRecordGrammarStep::Fault=>break Some(false),_=>panic!()}};
        assert_eq!(terminal,if cancel_after>0{None}else{Some(valid)},"{input}");
        if cancel_after>0 {assert!(grammar.parser_position().unwrap()>0);}
        let short=RetainedCloneGrant{maximum_copy_bytes:0,..STOCK};job.turn(short,|cx|{let Some((result,work))=cx.with_original_effect(short,|_,effect|grammar.take_parser(effect))? else{panic!()};assert!(result?.is_none());assert_eq!(work,0);Ok(())}).unwrap();
        if terminal==Some(true) {let value=job.turn(STOCK,|cx|{let Some((result,work))=cx.with_original_effect(STOCK,|_,effect|grammar.take_value(effect))? else{panic!()};let (value,receipt)=result?.unwrap();receive_original_retained_work::<ValueError>(cx,RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(receipt)),work})?;Ok(value)}).unwrap();retire(&mut job,value);}
        else if terminal==Some(false) {let error=job.turn(STOCK,|cx|{let Some((result,work))=cx.with_original_effect(STOCK,|_,effect|grammar.take_error(effect))? else{panic!()};let (error,receipt)=result?.unwrap();receive_original_retained_work::<ValueError>(cx,RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(receipt)),work})?;Ok(error)}).unwrap();retire(&mut job,error);}
        let parser=job.turn(STOCK,|cx|{let Some((result,work))=cx.with_original_effect(STOCK,|_,effect|grammar.take_parser(effect))? else{panic!()};let (parser,receipt)=result?.unwrap();receive_original_retained_work::<ValueError>(cx,RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(receipt)),work})?;Ok(parser)}).unwrap();
        retire(&mut job,parser);job.retire(STOCK);
    }
}
