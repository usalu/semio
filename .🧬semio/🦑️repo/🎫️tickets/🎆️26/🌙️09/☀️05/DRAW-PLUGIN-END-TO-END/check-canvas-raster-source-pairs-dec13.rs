
use raster_pair::take_canvas_raster_source;

#[test]
fn raster_source_tuples_transfer_exact_original_strings() {
    let source=r#"[["z","data:image/png;base64,abc="],["a","label with [brackets] and \"quotes\""]]"#;
    let mut job=caller();
    let mut sequence=make_sequence(&mut job,source.to_owned(),CanvasRecordLayout::RasterSourceArray);
    let mut accept=|_|true;
    let mut control=NativeDecodeControl::new(STOCK.maximum_capacity_bytes,&mut accept);
    let mut tuples=Vec::new();
    let mut complete=false;
    for _ in 0..2048 {
        match undertake(&mut job,|effect|sequence.step(&mut control,effect)) {
            Step::Pending=>{},
            Step::PrivateRecord(mut owner)=>{
                let Some(DslValue::Array(items))=owner.original() else { panic!("wire tuple"); };
                let [DslValue::String(asset),DslValue::String(data)]=items.as_slice() else { panic!("wire strings"); };
                let pointers=(asset.as_ptr(),data.as_ptr());
                let no_copy=RetainedCloneGrant { maximum_copy_bytes:0,..STOCK };
                job.turn(no_copy,|cx|{
                    let (result,work)=cx.with_original_effect(no_copy,|_,effect|take_canvas_raster_source(&mut owner,effect))?.unwrap();
                    assert!(result?.is_none());
                    assert_eq!(work,0);
                    Ok(())
                }).unwrap();
                let tuple=job.turn(STOCK,|cx|{
                    let (result,work)=cx.with_original_effect(STOCK,|_,effect|take_canvas_raster_source(&mut owner,effect))?.unwrap();
                    let (tuple,receipt)=result?.unwrap();
                    assert_eq!(work,1);
                    assert_eq!(receipt.retained_capacity_bytes,0);
                    receive_original_retained_work::<ValueError>(cx,RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(receipt)),work})?;
                    Ok(tuple)
                }).unwrap();
                assert_eq!((tuple.0.as_ptr(),tuple.1.as_ptr()),pointers);
                retire(&mut job,owner);
                tuples.push(tuple);
            }
            Step::Complete=>{complete=true;break;}
            _=>panic!("valid raster source must not fault"),
        }
    }
    assert!(complete);
    assert_eq!(tuples.len(),2);
    assert_eq!(tuples[0],("z".into(),"data:image/png;base64,abc=".into()));
    assert_eq!(tuples[1],("a".into(),"label with [brackets] and \"quotes\"".into()));
    assert_eq!(serde_json::from_str::<Vec<(String,String)>>(source).unwrap(),tuples);
    for (key,value) in tuples {
        retire(&mut job,ControlledRetirement::retain(key));
        retire(&mut job,ControlledRetirement::retain(value));
    }
    close_sequence(&mut job,&mut sequence);
    job.retire(STOCK);
}
