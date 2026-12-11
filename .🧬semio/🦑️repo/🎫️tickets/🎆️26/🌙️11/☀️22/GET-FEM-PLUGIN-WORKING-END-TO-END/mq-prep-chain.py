p='C:/semio/🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/⚙️engine/🧳️bundle/🦀️.rs'
s=open(p,encoding='utf8',newline='').read()
old='''                    Ok(items) => {
                        let preparation_grant = ArtifactStoreOneItemGrant { maximum_items: items, ..grant };
                        let call_effects_before = receiving.actual_work();
                        let result=owner.advance_with_turn_ceiling(body, preparation_grant, turn_ceiling, receiving);
                        let reported=owner.last_turn_work();
                        let observed=u64::try_from(receiving.actual_work().saturating_sub(call_effects_before)).unwrap_or(u64::MAX);
                        publication.turn_work=reported.max(observed);
                        result.and_then(|step|validate_original_preparation_step(step,preparation_grant,owner.prepared().is_some()).map_err(Into::into))
                    }'''
new='''                    Ok(items) => {
                        let preparation_grant = ArtifactStoreOneItemGrant { maximum_items: items, ..grant };
                        let call_effects_before = receiving.actual_work();
                        let mut combined = RetainedCloneProgress::default();
                        let mut chained = None::<(semio_os_store_one_item::ArtifactStoreOneItemCheckpoint, bool)>;
                        let mut reported = 0u64;
                        let mut runs = 0usize;
                        let result = loop {
                            let left = ArtifactStoreOneItemGrant::from_retained(unspent(preparation_grant.retained_grant(), combined));
                            let step = owner.advance_with_turn_ceiling(body, left, turn_ceiling, receiving).and_then(|step| validate_original_preparation_step(step, left, owner.prepared().is_some()).map_err(Into::into));
                            reported = reported.saturating_add(owner.last_turn_work());
                            let done = |chained: Option<(semio_os_store_one_item::ArtifactStoreOneItemCheckpoint, bool)>, combined: RetainedCloneProgress| chained.map(|(checkpoint, prepared)| {
                                let ownership = RetainedCloneProgress { copied_items: combined.copied_items.min(items), ..combined };
                                if prepared { ArtifactStoreOneItemPreparationStep::Prepared(checkpoint, ownership) } else { ArtifactStoreOneItemPreparationStep::Progress(checkpoint, ownership) }
                            });
                            match step {
                                Ok(ArtifactStoreOneItemPreparationStep::Progress(checkpoint, progress)) if progress != RetainedCloneProgress::default() => {
                                    combined = combined.saturating_add(progress);
                                    chained = Some((checkpoint, false));
                                    runs += 1;
                                    if runs >= PREPARATION_RUN_STEPS { break Ok(done(chained, combined).expect("a chained preparation step")) }
                                }
                                Ok(ArtifactStoreOneItemPreparationStep::Prepared(checkpoint, progress)) => {
                                    combined = combined.saturating_add(progress);
                                    break Ok(done(Some((checkpoint, true)), combined).expect("a prepared preparation step"))
                                }
                                other => break match (done(chained, combined), other) {
                                    (Some(step), _) => Ok(step),
                                    (None, other) => other,
                                },
                            }
                        };
                        let observed=u64::try_from(receiving.actual_work().saturating_sub(call_effects_before)).unwrap_or(u64::MAX);
                        publication.turn_work=reported.max(observed);
                        result
                    }'''
assert s.count(old)==1
s=s.replace(old,new)
a='''/// 🧮️ What a unit grant still funds after `spent`.'''
b='''/// 🔗️ Preparation advances one batched item may chain inside one turn: each is its own exactly quoted unit funded by what the item has not spent and the item reports ONE item, so the canonical seal and build of a small edit (a window config record, say) costs one host-turn item per funded window of steps instead of one per step. The prepared edit is the same: only the turn that runs a step changes.
const PREPARATION_RUN_STEPS:usize=32;

/// 🧮️ What a unit grant still funds after `spent`.'''
assert s.count(a)==1
s=s.replace(a,b)
open(p,'w',encoding='utf8',newline='').write(s)
