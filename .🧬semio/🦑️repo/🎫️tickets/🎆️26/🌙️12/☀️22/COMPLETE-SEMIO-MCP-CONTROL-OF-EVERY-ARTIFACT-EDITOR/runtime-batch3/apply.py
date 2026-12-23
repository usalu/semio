"""Core round 54 runtime fixes, batch 3: one product fix (cancelled preview before admission) and four stale laws."""
import os,sys; T=os.path.dirname(os.path.dirname(os.path.abspath(__file__))); sys.path.insert(0,T+'/runtime-preview'); from rt_edit import edit
P='🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/'
edit(P+'👷️job/🦀️.rs',
 '    if let Some(pending)=owner.pending.as_mut(){pending.admit_pending_batch(owner.config,&mut owner.session,cx)?;return Ok(None)}\n',
 '    if owner.pending.is_some()&&cx.is_cancelled(){owner.verdict=Some(Err(Fault::new(FaultOrigin::Framework,FaultCode::new("interactive-job.cancelled"),format!("the preview of action \'{verb}\' was cancelled")).into()));owner.begin_close();return Ok(None)}\n    if let Some(pending)=owner.pending.as_mut(){pending.admit_pending_batch(owner.config,&mut owner.session,cx)?;return Ok(None)}\n')
edit(P+'🪟️window/🫧️transient/🧪️tests/🔁️document-replacement/🦀️.rs',
 '        fresh.finish();\n        assert_eq!(cancellations.handle().active_operation_count(), 0);\n        cancellations.close_lease(fresh);\n',
 '        fresh.finish();\n        cancellations.close_lease(fresh);\n        assert_eq!(cancellations.handle().active_operation_count(), 0);\n')
J=P+'🧪️tests/🔬️app-artifact-reserved-tool-job/🦀️.rs'
edit(J,"        assert_eq!(cx.with_retained_loan(funded,|same|retained.close_step(same)).unwrap(),semio_framework_job::InteractiveJobCloseStep::Pending{progress:RetainedCloneProgress{copied_items:1,copied_bytes:std::mem::size_of::<semio_framework_job::Operation>(),..Default::default()}});\n","")
edit(J,"        assert_eq!(step,semio_framework_job::InteractiveJobCloseStep::Complete{progress:RetainedCloneProgress{copied_items:1,copied_bytes:handle,released_bytes:heap.released_bytes,..Default::default()}});\n        assert!(retained.terminal_is_empty());\n",
 "        assert_eq!(step,semio_framework_job::InteractiveJobCloseStep::Pending{progress:RetainedCloneProgress{copied_items:1,copied_bytes:handle,released_bytes:heap.released_bytes,..Default::default()}});\n        assert!(retained.terminal_is_empty());\n        assert_eq!(cx.with_retained_loan(funded,|same|retained.close_step(same)).unwrap(),semio_framework_job::InteractiveJobCloseStep::Complete{progress:Default::default()});\n")
edit(P+'🧪️tests/🔬️plugin-runtime-plugin-builder-contract-part-7/🏗️media-result-close-destructor-and-builder/🦀️.rs',
 'let error = artifact_app_laws::dispatch_fixture_action(&mut app, "watchdogOverrun", None, &meta(), &mut identity, cx, mounted_policy.maintenance).await.expect_err("an unproved operation must fail before an over-budget reducer starts");',
 'let error = artifact_app_laws::dispatch_original_fixture_command(&mut app, &TestCommand::WatchdogOverrun, &meta(), artifact_app_laws::fixture_mounted_policy(), &mut identity, cx).await.expect_err("an unproved operation must fail before an over-budget reducer starts");')
D=P+'⚛️reactor/🏃️runtime/🔄️exchange/🔀️plugin-exchange/📦️document-archive-commands/🧪️tests/🪪️documentless/🦀️.rs'
edit(D,"""            AppInstance { id: instance_id, app, surface_contexts: Default::default() }, policy)));
    let operation =""","""            AppInstance { id: instance_id, app, surface_contexts: Default::default() }, policy)));
    runtime.instance_actors.borrow_mut().insert_admitted(instance_id, semio_plugin_reactor_lifecycle::life_instance_registry::RuntimeActorAuthority::new(protocol::LOCAL_ACTOR_ID).expect("original fixture actor authority"));
    let operation =""")
