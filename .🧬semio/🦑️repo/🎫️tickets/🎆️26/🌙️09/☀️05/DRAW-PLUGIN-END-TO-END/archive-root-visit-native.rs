use crate::fixture::OriginalFixtureCaller;
use crate::archive_root_index::Root;
use crate::archive_root_visit::{ArchiveRootFrontier, ArchiveRootObservation, ArchiveRootVisit};
use semio_framework_job::{OriginalTurnFailure, StepContext};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, ValueError};

fn drive(cx:&mut StepContext<'_>, f:impl FnOnce(&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneProgress,ValueError>) -> Result<(),OriginalTurnFailure> {
    let grant=cx.retained_grant();
    let Some((result,work))=cx.with_original_source_effect(grant,|_,effect|f(effect))? else { return Ok(()) };
    cx.consume_work(work);
    let progress=result.map_err(|error|OriginalTurnFailure::debit_original(error,cx))?;
    cx.consume_retained(progress)?;
    Ok(())
}

#[test]
fn archive_visitor_admits_one_ordered_generation_fenced_roster() {
    let law:serde_json::Value=serde_json::from_str(include_str!(env!("DRAW_ARCHIVE_ROOT_LAW"))).unwrap();
    let field=|key:&str|law[key].as_u64().unwrap();
    let frontier=ArchiveRootFrontier{operation:field("operation"),parent_generation:field("parentGeneration"),child_generation:field("childGeneration")};
    let mut caller=OriginalFixtureCaller::admit().unwrap();
    let mut foreign=OriginalFixtureCaller::admit().unwrap();
    let mut visit=caller.host_turn(|cx|Ok(ArchiveRootVisit::new(frontier,cx.original_source_turn_identity().unwrap())?)).unwrap();
    assert!(visit.sealed_roots(frontier).unwrap().is_none());
    let mut matches=0;
    for _ in 0..1024 {
        if visit.sealed_roots(frontier).unwrap().is_some() { break; }
        caller.host_turn(|cx|drive(cx,|effect|visit.step(frontier,64,effect,|positions| {
            let item=&law["events"][positions[0]];
            if item.is_null() { return Ok(ArchiveRootObservation::Complete); }
            positions[0]+=1;
            matches+=1;
            let name=item.as_str().unwrap();
            if name=="pending" { return Ok(ArchiveRootObservation::Pending); }
            Ok(ArchiveRootObservation::Root(Root{digest:[u8::from_str_radix(name,16).unwrap();32],size:324,pages:1}))
        }))).unwrap();
    }
    assert_eq!(matches,law["events"].as_array().unwrap().len());
    let changed=ArchiveRootFrontier {child_generation:field("changedChildGeneration"),..frontier};
    assert!(visit.sealed_roots(changed).is_err());
    let refused=foreign.host_turn(|cx|drive(cx,|effect|visit.step(frontier,64,effect,|_|panic!("foreign source entered visitor"))));
    assert!(refused.is_err());
    let roster=visit.sealed_roots(frontier).unwrap().expect("sealed after exact cursor exhaustion");
    assert_eq!(roster.len(),law["expected"].as_array().unwrap().len());
    for (rank,digest) in law["expected"].as_array().unwrap().iter().enumerate() {
        caller.host_turn(|cx|drive(cx,|effect|{
            let (root,progress)=roster.read(rank,effect)?.unwrap();
            assert_eq!(root.digest,[u8::from_str_radix(digest.as_str().unwrap(),16).unwrap();32]);
            Ok(progress)
        })).unwrap();
    }
    let mut export=caller.host_turn(|cx|Ok(crate::archive_export_roster::ArchiveExportRosterWriter::new(
        &visit,frontier,cx.original_source_turn_identity().unwrap())?)).unwrap();
    let mut roster_bytes=None;
    let premature=caller.host_turn(|cx|drive(cx,|effect|export.take(&mut roster_bytes,frontier,false,effect)));
    assert!(premature.is_err());
    for _ in 0..=law["expected"].as_array().unwrap().len(){
        caller.host_turn(|cx|drive(cx,|effect|export.advance(&visit,frontier,effect))).unwrap();
    }
    let stale=caller.host_turn(|cx|drive(cx,|effect|export.take(&mut roster_bytes,changed,false,effect)));
    assert!(stale.is_err());
    caller.host_turn(|cx|drive(cx,|effect|export.take(&mut roster_bytes,frontier,false,effect))).unwrap();
    let bytes=roster_bytes.unwrap();
    assert_eq!(bytes.as_slice(),include_bytes!(env!("DRAW_ARCHIVE_EXPORT_PROOF")));
    let mut receipt_close=semio_framework_value::retirement::controlled::ControlledRetirement::retain(bytes);
    for _ in 0..1024 {
        if receipt_close.terminal_is_empty(){break;}
        caller.host_turn(|cx|cx.with_original_retirement(|cx|{
            let bytes=cx.retained_grant().maximum_copy_bytes;
            let demand=receipt_close.next_demand(bytes)?;
            semio_framework_job::close_original_effect_step(cx,demand,|effect|receipt_close.step(bytes,effect))?;
            Ok(())
        })).unwrap();
    }
    assert!(receipt_close.terminal_is_empty());
    let mut roots=None;
    caller.host_turn(|cx|drive(cx,|effect|visit.return_roots(&mut roots,effect))).unwrap();
    assert!(visit.sealed_roots(frontier).unwrap().is_none());
    let mut close=semio_framework_value::retirement::controlled::ControlledRetirement::retain(roots.unwrap());
    for _ in 0..1024 {
        if close.terminal_is_empty(){break;}
        caller.host_turn(|cx|cx.with_original_retirement(|cx|{
            let bytes=cx.retained_grant().maximum_copy_bytes;
            let demand=close.next_demand(bytes)?;
            semio_framework_job::close_original_effect_step(cx,demand,|effect|close.step(bytes,effect))?;
            Ok(())
        })).unwrap();
    }
    assert!(close.terminal_is_empty());
    let mut unsupported=caller.host_turn(|cx|Ok(ArchiveRootVisit::new(frontier,cx.original_source_turn_identity().unwrap())?)).unwrap();
    let mut events=law["unsupported"].as_array().unwrap().iter();
    caller.host_turn(|cx|drive(cx,|effect|unsupported.step(frontier,64,effect,|position|{
        assert_eq!(events.next().unwrap(),"pending");
        position[0]+=1;
        Ok(ArchiveRootObservation::Pending)
    }))).unwrap();
    let refused=caller.host_turn(|cx|drive(cx,|effect|unsupported.step(frontier,64,effect,|position|{
        assert_eq!(position[0],1);
        assert_eq!(events.next().unwrap(),"unsupported");
        Ok(ArchiveRootObservation::Unsupported)
    })));
    assert!(refused.is_err());
    assert!(unsupported.sealed_roots(frontier).unwrap().is_none());
    let mut roots=None;
    caller.host_turn(|cx|drive(cx,|effect|unsupported.return_roots(&mut roots,effect))).unwrap();
    assert!(roots.take().unwrap().is_empty());
    let mut command=crate::archive_export_owner::ArchiveExportOwner::empty();
    let mut ready=false;
    for _ in 0..1024 {
        ready=caller.host_turn(|cx|command.advance(frontier,cx,|positions|{
            let item=&law["events"][positions[0]];
            if item.is_null(){return Ok(ArchiveRootObservation::Complete);}
            positions[0]+=1;
            let name=item.as_str().unwrap();
            if name=="pending"{return Ok(ArchiveRootObservation::Pending);}
            Ok(ArchiveRootObservation::Root(Root{digest:[u8::from_str_radix(name,16).unwrap();32],size:324,pages:1}))
        })).unwrap();
        if ready{break;}
    }
    assert!(ready);
    assert!(command.take(changed).is_err());
    let bytes=command.take(frontier).unwrap();
    assert_eq!(bytes.as_slice(),include_bytes!(env!("DRAW_ARCHIVE_EXPORT_PROOF")));
    let mut command_close=semio_framework_value::retirement::controlled::ControlledRetirement::retain((command,bytes));
    for _ in 0..1024 {
        if command_close.terminal_is_empty(){break;}
        caller.host_turn(|cx|cx.with_original_retirement(|cx|{
            let bytes=cx.retained_grant().maximum_copy_bytes;
            let demand=command_close.next_demand(bytes)?;
            semio_framework_job::close_original_effect_step(cx,demand,|effect|command_close.step(bytes,effect))?;
            Ok(())
        })).unwrap();
    }
    assert!(command_close.terminal_is_empty());
    caller.retire_host().unwrap();
    foreign.retire_host().unwrap();
}
