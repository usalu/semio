use semio_framework_io_binary_source::*;
use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller, OriginalTurnFailure, receive_original_retained_work};
use semio_framework_value::{RetainedCloneGrant, RetainedCloneProgress, RetainedWorkPoll};
use semio_framework_value::retirement::controlled::ControlledRetirement;

const SOURCE:&str="data:image/png;base64,TWFu";
const GRANT:RetainedCloneGrant=RetainedCloneGrant{maximum_items:1024,maximum_copy_bytes:1<<20,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:128};
const STOCK:RetainedCloneGrant=RetainedCloneGrant{maximum_items:1<<24,maximum_copy_bytes:1<<30,maximum_capacity_bytes:1<<30,maximum_release_bytes:1<<30,maximum_depth:128};

fn caller(id:u64)->OriginalJobFixtureCaller{
    let mut caller=OriginalJobFixtureCaller::admit(OperationId(id),Generation(9),STOCK,||Some(0),u64::MAX,1<<30);
    caller.retain_dispatch().unwrap();
    caller.renew_each_turn(1024,1<<30);
    caller
}
fn request(job:&mut BinarySourceJob,caller:&mut OriginalJobFixtureCaller)->BinarySourceStorageRequest {
    for _ in 0..1024 {
        let issued=caller.turn(GRANT,|cx|{
            let ((request,progress),work)=cx.with_original_source_effect(GRANT,|_,effect|{
                if let Some((request,_))=job.preallocated_source_demand(42,effect) {
                    return (Some(request),RetainedCloneProgress::default());
                }
                let (result,progress)=job.advance_one_effect(SOURCE,effect);
                result.unwrap();
                (None,progress)
            })?.unwrap();
            cx.consume_fuel(work as u64);
            cx.consume_retained(progress)?;
            Ok::<_,OriginalTurnFailure>(request)
        }).unwrap();
        if let Some(request)=issued{return request;}
    }
    panic!("binary request did not reach validated source");
}
#[test]
fn same_source_reissues_unfunded_and_funded_retry_without_duplicate_backing(){
    let mut job=BinarySourceJob::new(BinarySourceInput{mime:"image/png",data:SOURCE,min_bytes:1,max_source_bytes:1024,max_bytes:1024,max_work:1000}).unwrap();
    let mut issuing=caller(1001);
    let mut storage=Some(BinarySourceStorage::empty(request(&mut job,&mut issuing)));
    let denied=RetainedCloneGrant{maximum_capacity_bytes:0,..GRANT};
    issuing.turn(denied,|cx|{
        let (step,work)=cx.with_original_source_effect(denied,|_,effect|reserve_binary_source_storage(storage.as_mut().unwrap(),effect))?.unwrap();
        assert!(matches!(step,BinarySourceStorageStep::Pending));
        assert_eq!(work,0);
        Ok::<_,OriginalTurnFailure>(())
    }).unwrap();
    assert_eq!(storage.as_ref().unwrap().capacity(),0);

    let mut foreign=caller(1002);
    let other=request(&mut job,&mut foreign);
    foreign.turn(GRANT,|cx|{
        let (result,work)=cx.with_original_source_effect(GRANT,|_,effect|storage.as_mut().unwrap().reissue_original_request(other,effect))?.unwrap();
        assert!(result.is_err());
        assert_eq!(work,0);
        Ok::<_,OriginalTurnFailure>(())
    }).unwrap();
    foreign.retire_exact();

    issuing.retain_dispatch().unwrap();
    let next=request(&mut job,&mut issuing);
    let no_copy=RetainedCloneGrant{maximum_copy_bytes:0,..GRANT};
    issuing.turn(no_copy,|cx|{
        let (result,work)=cx.with_original_source_effect(no_copy,|_,effect|storage.as_mut().unwrap().reissue_original_request(next,effect))?.unwrap();
        assert!(result.unwrap().is_none());
        assert_eq!(work,0);
        Ok::<_,OriginalTurnFailure>(())
    }).unwrap();
    reissue(&mut issuing,&mut storage,next);
    issuing.turn(GRANT,|cx|{
        let (step,work)=cx.with_original_source_effect(GRANT,|_,effect|reserve_binary_source_storage(storage.as_mut().unwrap(),effect))?.unwrap();
        let BinarySourceStorageStep::Ready(progress)=step else {panic!("binary allocation did not complete")};
        cx.consume_fuel(work as u64);
        cx.consume_retained(progress)?;
        Ok::<_,OriginalTurnFailure>(())
    }).unwrap();
    let pointer=storage.as_ref().unwrap().backing_ptr();
    assert!(storage.as_ref().unwrap().is_funded());

    issuing.retain_dispatch().unwrap();
    let next=request(&mut job,&mut issuing);
    issuing.turn(GRANT,|cx|{
        let (result,work)=cx.with_original_source_effect(GRANT,|_,effect|job.install_preallocated_source(42,&mut storage,effect))?.unwrap();
        assert!(result.unwrap().is_none());
        assert_eq!(work,0);
        Ok::<_,OriginalTurnFailure>(())
    }).unwrap();
    reissue(&mut issuing,&mut storage,next);
    assert_eq!(storage.as_ref().unwrap().backing_ptr(),pointer);
    issuing.turn(GRANT,|cx|{
        let (result,work)=cx.with_original_source_effect(GRANT,|_,effect|job.install_preallocated_source(42,&mut storage,effect))?.unwrap();
        cx.consume_fuel(work as u64);
        cx.consume_retained(result.unwrap().unwrap())?;
        Ok::<_,OriginalTurnFailure>(())
    }).unwrap();
    assert!(storage.is_none());
    for _ in 0..1024 {
        if job.result().is_ok(){break;}
        issuing.turn(GRANT,|cx|{
            let ((result,progress),work)=cx.with_original_source_effect(GRANT,|_,effect|job.advance_one_effect(SOURCE,effect))?.unwrap();
            result.unwrap();
            cx.consume_fuel(work as u64);
            cx.consume_retained(progress)?;
            Ok::<_,OriginalTurnFailure>(())
        }).unwrap();
    }
    assert_eq!(job.result().unwrap(),b"Man");
    let mut retired=ControlledRetirement::retain(job);
    for _ in 0..10000 {
        if retired.terminal_is_empty(){break;}
        issuing.turn(GRANT,|cx|{
            let (poll,_)=cx.with_original_source_effect(GRANT,|_,effect|retired.step(1024,effect))?.unwrap();
            if let RetainedWorkPoll::Complete(turn)=poll{receive_original_retained_work(cx,turn)?;}
            Ok::<_,OriginalTurnFailure>(())
        }).unwrap();
    }
    assert!(retired.terminal_is_empty());
    issuing.retire_exact();
}

fn reissue(issuing:&mut OriginalJobFixtureCaller,storage:&mut Option<BinarySourceStorage>,request:BinarySourceStorageRequest) {
    issuing.turn(GRANT,|cx|{
        let (result,work)=cx.with_original_source_effect(GRANT,|_,effect|storage.as_mut().unwrap().reissue_original_request(request,effect))?.unwrap();
        let progress=result.unwrap().unwrap();
        assert_eq!(progress.retained_capacity_bytes,0);
        assert!(progress.copied_bytes>0);
        cx.consume_fuel(work as u64);
        cx.consume_retained(progress)?;
        Ok::<_,OriginalTurnFailure>(())
    }).unwrap();
}
