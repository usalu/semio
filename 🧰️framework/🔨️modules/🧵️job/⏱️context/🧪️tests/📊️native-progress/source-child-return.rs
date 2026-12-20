//! 🧳️ The original Source moves and releases one pristine native child.

use super::{account, caller, close, measured};
use semio_framework_job_context_step::OriginalSourceReceivingChild;
use semio_framework_value::{RetainedCloneProgress, RetirementDemand, ValueError};
use semio_framework_value_control_contract::{
    OriginalConstructionAcceptStatus, OriginalConstructionAction, OriginalConstructionCompletion,
    OriginalConstructionLoan, OriginalEffectReply, OriginalWorkActionIdentity,
    OriginalWorkActionProof, OriginalWorkBorrow, RetainedCloneGrant,
};
use semio_framework_value_native_owned::owned::NativeReceivingChild;
use semio_framework_value_native_owned::native_decoding::OriginalConstructionAcceptedProof;

fn grant(
    construction: &mut OriginalConstructionLoan<'_>,
    work: &OriginalWorkBorrow<'_>,
    demand: RetirementDemand,
) -> (Option<OriginalConstructionAction>, RetainedCloneGrant) {
    let mut action = None;
    construction.begin(demand, &mut action, work).unwrap();
    construction.quote(action.as_mut().unwrap()).unwrap();
    let grant = construction.recover_grant(action.as_mut().unwrap()).unwrap().unwrap().unwrap();
    (action, grant)
}

fn post(
    construction: &mut OriginalConstructionLoan<'_>,
    action: &mut Option<OriginalConstructionAction>,
    progress: RetainedCloneProgress,
) {
    construction.post(action.as_mut().unwrap(), progress, None).unwrap();
    assert_eq!(
        construction.recover_accept(action.as_mut().unwrap()).unwrap(),
        Some(OriginalConstructionAcceptStatus::Accepted),
    );
}

fn finish(
    work: &mut OriginalWorkBorrow<'_>,
    action: Option<OriginalWorkActionIdentity>,
    actual: u128,
) -> Option<OriginalWorkActionProof> {
    let mut partial = None;
    assert!(work.settle_partial_into(action, &mut partial).unwrap());
    let (_, _, _, admitted, refused) = partial.take().unwrap().into_parts();
    assert!(admitted && refused.is_none());
    let mut proof = None;
    assert!(work.commit(actual, action, &mut proof).unwrap());
    proof
}

#[test]
fn the_accepted_original_post_returns_a_vacant_child() {
    let law: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/source-child-return.json")).unwrap();
    let mut caller = caller();
    let mut decoder = caller.admitted_decoder();
    let mut completed = false;
    for _ in 0..64 {
        if completed { break; }
        measured(&mut caller, &mut decoder, |cx| {
            let movement = OriginalSourceReceivingChild::movement_demand();
            let payout = OriginalConstructionCompletion::demand();
            let floor = RetirementDemand {
                copy_bytes: 2 * (movement.copy_bytes + payout.copy_bytes),
                depth: movement.depth.max(payout.depth),
                ..Default::default()
            };
            let mut out = None;
            let opened = account(cx, |cx| {
                cx.with_native_receiving_work_value(&mut out, floor, |native, _, _| {
                    native.with_original_work_and_construction(|work, construction| {
                        let mut input = Some(NativeReceivingChild::<ValueError>::default());
                        let mut owner = None;
                        let mut returned = None;
                        let (mut original, _) = grant(construction, work, movement);
                        let (mut action, mut receipt, mut claim) = (None, None, None);
                        assert_eq!(work.prepare(1, &mut action).unwrap(), Some(true));
                        let moved = {
                            let mut scope = work.performed_scope(action, &mut receipt, &mut claim)?;
                            let mut effect = scope.construction_effect(construction, original.as_mut().unwrap(), 1)?;
                            let mut reply = None;
                            drop(OriginalSourceReceivingChild::take(
                                &mut input, &mut owner, &mut effect, OriginalEffectReply::borrow(&mut reply)?,
                            )?);
                            reply.take().unwrap().unwrap().progress()
                        };
                        assert_eq!(input.is_some(), law["inputAfterTake"].as_bool().unwrap());
                        assert_eq!(owner.is_some(), law["ownerAfterTake"].as_bool().unwrap());
                        let mut semantic = finish(work, action, claim.take().unwrap()?);
                        post(construction, &mut original, moved);
                        work.finish_retained(&mut semantic, &mut action)?;

                        let (mut payout_action, payout_grant) = grant(construction, work, payout);
                        let (mut receipt, mut claim, mut completion, mut marker) = (None, None, None, None);
                        assert_eq!(work.prepare(1, &mut action).unwrap(), Some(true));
                        let published = {
                            let witness = construction.witness(payout_action.as_ref().unwrap())?;
                            let mut scope = work.performed_scope(action, &mut receipt, &mut claim)?;
                            let mut effect = scope.effect(payout_grant, 1, &mut marker)?;
                            construction.stage_completion(&mut original, &mut completion, &witness, &mut effect).result?.unwrap()
                        };
                        let mut proof = finish(work, action, claim.take().unwrap()?);
                        post(construction, &mut payout_action, published);
                        assert!(construction.publish_completion(completion.as_mut().unwrap(), payout_action.as_mut().unwrap(), work, proof.as_ref().unwrap())?);
                        construction.finish_accepted(&mut payout_action)?;
                        work.finish(&mut proof, &mut action)?;

                        let accepted = OriginalConstructionAcceptedProof::authenticate(
                            construction, completion.as_ref().unwrap(), work, semantic.as_ref().unwrap(),
                        )?.unwrap();
                        let (mut return_action, _) = grant(construction, work, movement);
                        let (mut receipt, mut claim) = (None, None);
                        assert_eq!(work.prepare(1, &mut action).unwrap(), Some(true));
                        let moved_back = {
                            let mut scope = work.performed_scope(action, &mut receipt, &mut claim)?;
                            let mut effect = scope.construction_effect(construction, return_action.as_mut().unwrap(), 1)?;
                            let mut reply = None;
                            drop(OriginalSourceReceivingChild::release(
                                &mut owner, &mut returned, &accepted, &mut effect, OriginalEffectReply::borrow(&mut reply)?,
                            )?);
                            reply.take().unwrap().unwrap().progress()
                        };
                        let mut proof = finish(work, action, claim.take().unwrap()?);
                        post(construction, &mut return_action, moved_back);
                        construction.finish_accepted(&mut return_action)?;
                        work.finish(&mut proof, &mut action)?;
                        assert_eq!(owner.is_some(), law["ownerAfterReturn"].as_bool().unwrap());
                        assert_eq!(returned.as_ref().is_some_and(|child| child.terminal_is_empty() && child.effect_is_pristine()), law["returnedVacant"].as_bool().unwrap());

                        drop(semantic.take());
                        let (mut retirement, retirement_grant) = grant(construction, work, completion.as_ref().unwrap().release_demand());
                        let (mut receipt, mut claim) = (None, None);
                        assert_eq!(work.prepare(1, &mut action).unwrap(), Some(true));
                        let retired = {
                            let mut scope = work.performed_scope(action, &mut receipt, &mut claim)?;
                            let mut effect = scope.effect(retirement_grant, 1, &mut marker)?;
                            construction.retire_completion(&mut completion, retirement.as_ref().unwrap(), &mut effect).result?.unwrap()
                        };
                        let mut proof = finish(work, action, claim.take().unwrap()?);
                        post(construction, &mut retirement, retired);
                        construction.finish_accepted(&mut retirement)?;
                        work.finish(&mut proof, &mut action)?;
                        assert!(completion.is_none());
                        Ok(())
                    })
                })
            })?;
            if opened {
                account(cx, |_| out.take().unwrap().into_result().unwrap());
                cx.consume_receiving_retained(cx.receiving_issued_grant().unwrap(), cx.receiving_child_progress())?;
                completed = true;
            }
            Ok(())
        });
    }
    assert!(completed, "the admitted Source did not open a receiving scope");
    close(caller, decoder);
}
