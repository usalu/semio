
use compact_scope_build::{CanvasCompactScopeBuild,CanvasScopeBuildStep};
use indexed_scope_planner::CanvasCompactScopeOp as Op;
use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller, RetainedCloneGrant, RetainedCloneProgress, receive_original_retained_work};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneStep, RetainedWorkOutcome, ValueError};

const STOCK:RetainedCloneGrant=RetainedCloneGrant { maximum_items:65536,maximum_copy_bytes:1<<24,
    maximum_capacity_bytes:1<<24,maximum_release_bytes:1<<24,maximum_depth:128 };
const TURN:RetainedCloneGrant=RetainedCloneGrant { maximum_items:1,maximum_copy_bytes:8192,
    maximum_capacity_bytes:65536,maximum_release_bytes:65536,maximum_depth:8 };

fn caller()->OriginalJobFixtureCaller {
    OriginalJobFixtureCaller::admit(OperationId(91),Generation(9),STOCK,||Some(0),u64::MAX,1<<20)
}

fn original<T>(caller:&mut OriginalJobFixtureCaller, grant:RetainedCloneGrant,
    run:impl FnOnce(&mut RetainedAllocationEffect<'_>)->Result<(T,RetainedCloneProgress),ValueError>)
    -> (T,RetainedCloneProgress,Option<usize>,u128)
{
    caller.turn(grant,|cx| {
        let ((result,actual),work)=cx.with_original_effect(grant,|_,effect| {
            let result=run(effect);
            (result,*effect.actual())
        })?.unwrap();
        let (output,progress)=result?;
        receive_original_retained_work::<ValueError>(cx,RetainedWorkOutcome {
            result:Ok(RetainedCloneStep::Progress(progress)),work })?;
        Ok((output,progress,actual,work))
    }).unwrap()
}

fn begin(caller:&mut OriginalJobFixtureCaller, layers:&mut Option<Vec<CanvasLayer>>) -> CanvasCompactScopeBuild {
    original(caller,TURN,|effect|Ok(CanvasCompactScopeBuild::begin_original(layers,4,effect)?.unwrap())).0
}

#[test]
fn ready_scope_binds_same_layers_and_accounts_both_backings() {
    let mut caller=caller();
    let mut source=Some(serde_json::from_str::<Vec<CanvasLayer>>(
        r#"[{"groups":[{"id":"g","opacity":0.5,"blendMode":"multiply"}]},{"role":"meta"},{}]"#).unwrap());
    let pointer=source.as_ref().unwrap().as_ptr();
    let no_copy=RetainedCloneGrant { maximum_copy_bytes:0,..TURN };
    let (_,_,_,work)=original(&mut caller,no_copy,|effect| {
        assert!(CanvasCompactScopeBuild::begin_original(&mut source,4,effect)?.is_none());
        Ok(((),Default::default()))
    });
    assert_eq!(work,0);
    assert_eq!(source.as_ref().unwrap().as_ptr(),pointer);
    let mut build=begin(&mut caller,&mut source);
    assert!(source.is_none());
    let (_,receipt,_,work)=original(&mut caller,TURN,|effect|{
        *effect.actual()=Some(0);
        build.step_original(effect)
    });
    assert_eq!(receipt,Default::default());
    assert_eq!(work,0);
    let mut born=0;
    let mut retired=0;
    let mut allocations=0;
    let mut ready=false;
    for _ in 0..512 {
        let expected=build.next_demand().unwrap();
        let (step,receipt,actual,work)=original(&mut caller,TURN,|effect|build.step_original(effect));
        if expected.maximum_capacity_bytes!=0 {
            assert_eq!(actual,Some(expected.maximum_capacity_bytes));
            assert_eq!(receipt.retained_capacity_bytes,expected.maximum_capacity_bytes);
            allocations+=1;
        } else { assert_eq!(actual,None); }
        assert_eq!(work,1);
        born+=receipt.retained_capacity_bytes;
        retired+=receipt.released_bytes;
        match step {
            CanvasScopeBuildStep::Pending => {}
            CanvasScopeBuildStep::Ready => {ready=true;break;}
            CanvasScopeBuildStep::Rejected(error) => panic!("scope rejected: {error:?}"),
        }
    }
    assert!(ready);
    assert_eq!(allocations,2);
    let ((layers,mut ops),_,actual,work)=original(&mut caller,TURN,|effect|Ok(build.take_ready_original(effect)?.unwrap()));
    assert_eq!(work,1);
    assert_eq!(actual,None);
    assert_eq!(layers.as_ptr(),pointer);
    assert!(ops.matches_input(&layers));
    assert!(matches!(ops.get(0),Some(Op::BeginGroup(_))));
    assert_eq!(ops.get(1),Some(Op::Paint(0)));
    assert!(matches!(ops.get(2),Some(Op::EndGroup(_))));
    assert_eq!(ops.get(3),Some(Op::Paint(2)));
    assert_eq!(ops.len(),4);
    let (closed,release,_,work)=original(&mut caller,TURN,|effect|ops.close_original(effect));
    assert!(closed);
    assert_eq!(work,1);
    assert_eq!(born,retired+release.released_bytes);
    drop(layers);
    caller.retire(STOCK);
}

#[test]
fn cancel_never_surrenders_layers_before_all_quoted_releases() {
    let mut caller=caller();
    let mut source=Some(serde_json::from_str::<Vec<CanvasLayer>>(r#"[{}]"#).unwrap());
    let pointer=source.as_ref().unwrap().as_ptr();
    let mut build=begin(&mut caller,&mut source);
    let (_,birth,actual,_)=original(&mut caller,TURN,|effect|build.step_original(effect));
    assert_eq!(actual,Some(birth.retained_capacity_bytes));
    original(&mut caller,TURN,|effect|Ok(((),build.cancel_original(effect)?.unwrap())));
    let short=RetainedCloneGrant { maximum_release_bytes:0,..TURN };
    let (result,receipt,_,work)=original(&mut caller,short,|effect|build.close_original(effect));
    assert!(result.is_none());
    assert_eq!(receipt,Default::default());
    assert_eq!(work,0);
    let (result,release,_,work)=original(&mut caller,TURN,|effect|build.close_original(effect));
    assert!(result.is_none());
    assert_eq!(work,1);
    assert_eq!(birth.retained_capacity_bytes,release.released_bytes);
    let (result,_,_,work)=original(&mut caller,TURN,|effect|build.close_original(effect));
    assert_eq!(work,1);
    let returned=result.unwrap();
    assert_eq!(returned.as_ptr(),pointer);
    caller.retire(STOCK);
}
