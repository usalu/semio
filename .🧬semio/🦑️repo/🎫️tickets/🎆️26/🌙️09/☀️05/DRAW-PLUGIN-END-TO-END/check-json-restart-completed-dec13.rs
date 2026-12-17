
#[test]
fn completed_parser_restart_requires_the_original_copy_grant() {
    use semio_framework_pack_json::{JsonGrammarCursor,JsonMemberPolicy};
    let mut job=caller();
    let mut parser=JsonGrammarCursor::<DslValue>::new(JsonMemberPolicy::Reject);
    let mut accept=|_|true;
    let mut control=NativeDecodeControl::new(STOCK.maximum_capacity_bytes,&mut accept);
    job.turn(STOCK,|cx| {
        let (result,work)=cx.with_original_effect(STOCK,|_,effect|parser.restart_completed(effect))?.unwrap();
        assert!(result.is_err());
        assert_eq!(work,0);
        Ok(())
    }).unwrap();
    let input=br#"{"id":"a","value":"nonempty"}"#;
    let original=loop {
        let result=job.turn(STOCK,|cx| {
            let (result,work)=cx.with_original_effect(STOCK,|_,effect|parser.step_owned_source(input,64,&mut control,effect))?.unwrap();
            let progress=parser.normal_step_progress();
            receive_original_retained_work::<ValueError>(cx,RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(progress)),work})?;
            Ok(result.unwrap())
        }).unwrap();
        if let Some(value)=result { break value; }
    };
    let position=parser.position();
    assert_eq!(position,input.len());
    let short=RetainedCloneGrant { maximum_copy_bytes:0,..STOCK };
    job.turn(short,|cx| {
        let (result,work)=cx.with_original_effect(short,|_,effect|parser.restart_completed(effect))?.unwrap();
        assert!(result?.is_none());
        assert_eq!(work,0);
        Ok(())
    }).unwrap();
    assert_eq!(parser.position(),position);
    job.turn(STOCK,|cx| {
        let (result,work)=cx.with_original_effect(STOCK,|_,effect|parser.restart_completed(effect))?.unwrap();
        let progress=result?.unwrap();
        assert_eq!(progress.retained_capacity_bytes,0);
        assert_eq!(work,1);
        receive_original_retained_work::<ValueError>(cx,RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(progress)),work})?;
        Ok(())
    }).unwrap();
    assert_eq!(parser.position(),0);
    assert_eq!(parser.validated_position(),0);
    retire(&mut job,ControlledRetirement::retain(original));
    retire(&mut job,ControlledRetirement::retain(parser));
    job.retire(STOCK);
}
