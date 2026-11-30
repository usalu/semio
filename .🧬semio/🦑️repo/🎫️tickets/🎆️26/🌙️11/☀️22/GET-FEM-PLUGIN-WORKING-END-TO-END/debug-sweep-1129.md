# Debug Sweep 1129 (debugsweep)

Scope: `[DEBUG]` / `[TRACE]` / `l3d7` / ad-hoc `eprintln!` traces in the FEM plugin trees (`✏️s/🔌️plugins/🏗️fem`, `✏️s/🧑‍💻dev/🎭️variants/🏗️fem`) and in `🧰️framework`. Product diagnostic channels (`[TRACE]` lines gated by runtime diagnostics, renderer `log_debug*`, `[TRACE]` CLI output) and test assertion messages were kept.

## FEM trees

Removed (3d subset; the 2d `native.rs` was already clean, the variants tree has no hits):

- `🗿️artifacts/🧊️3d/.../✏️editor/🧵️session/🎞️visual-job/🧪️tests/🔬️unit/🦀️.rs`
  - removed `if verdict.is_fault() { eprintln!("numerical before=...") }` (around line 153)
  - removed the `let mut turns = 0;` counter and `turns += 1;`, which existed only for the trace
  - removed `eprintln!("FEM3D numerical terminal=... turns=...")` (around line 175)
- `🗿️artifacts/🧊️3d/.../✏️editor/🧵️session/🎞️visual-job/🧪️tests/⏱️settle/🦀️.rs`
  - removed line 97 `eprintln!("[DEBUG] house solve turns ...")`
  - removed line 165 `eprintln!("[DEBUG] house order ...")`; the destructuring now binds `_` for the three values that only the trace used
- `🗿️artifacts/🧊️3d/.../🎬️scene/🧪️tests/🔬️unit/🦀️.rs`
  - removed line 215 `eprintln!("MESHBYTES plain=... deformed=...")`
- `🗿️artifacts/🧊️3d/.../📚️examples/🌲️concrete-forest/🧪️tests/🧩️example/🦀️.rs`
  - removed the loop printing `eprintln!("concrete-forest sls ...")` for each SLS row (lines 167-169)

Kept in FEM: `assert!(..., "[TRACE] ...")` assertion messages in the unit test; `println!`/`eprintln!` in the generator/reader/bridge CLIs (product output).

Note: `concrete-forest` test file is not part of any Cargo package I could locate, so it could not be compiled-checked.

## Framework: removed

Statement-level removals (50 sites, `eprintln!`/`println!`/`let _ = writeln!(stderr)`/`console.log`/`process.std*.write` with a `[DEBUG]` first argument, whole line removed). Full list (file:line and text, cut at 150 chars) is below; the raw output is in `🗑️generated/debugsweep/applied.txt`.

```
🛍️products/💻️os/🔨️modules/🔌️plugin/⏪️time-travel/🗄️store-state/📬️finalize/🦀️.rs:15: eprintln!("[DEBUG] History finalization request actor differs from the local Store actor")
🛍️products/💻️os/🔨️modules/🔌️plugin/⏪️time-travel/🗄️store-state/📬️finalize/🦀️.rs:16: eprintln!("[DEBUG] History finalization request admitted during cancellation")
🛍️products/💻️os/🔨️modules/🔌️plugin/⏪️time-travel/🗄️store-state/📬️finalize/🦀️.rs:28: eprintln!( "[DEBUG] History finalization refused at stage {}, preparation {:?}: {} (value {:?}, fault {:?}, domain {:?}; receipt {:?}, context {:?}, w
🛍️products/💻️os/🔨️modules/🔌️plugin/⏪️time-travel/🗄️store-state/📬️finalize/🦀️.rs:52: eprintln!("[DEBUG] History finalization cancelled at stage {}", self.commit_stage)
🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🎟️context/🌉️call/📤️turn-output/🦀️.rs:202: eprintln!("[DEBUG] owned turn encoding single={single:?}, batched={batched:?}")
🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🎟️context/🌉️call/📤️turn-output/🦀️.rs:259: eprintln!("[DEBUG] owned turn retirement calls single={single}, batched={batched}, releases={}",normal.released_bytes)
🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🎟️context/🌉️call/📥️input/🧪️tests/📏️decode-turns/🦀️.rs:91: eprintln!("[DEBUG] {}: work {} vs {}, capacity {} vs {}, steps {} vs {}", row["name"], fast.work, generic.work, fast.receipt.retained_capacity_bytes, 
🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🎟️context/🌉️call/📥️input/🧪️tests/📏️decode-turns/🦀️.rs:110: eprintln!("[DEBUG] {} opening used {} vs {} work units, {} vs {} capacity bytes", row["name"], direct.work, generic.work, direct.receipt.retained_capa
🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🎟️context/🌉️call/📥️input/🧪️tests/📏️decode-turns/🦀️.rs:133: eprintln!("[DEBUG] {}: work {} vs {}, capacity {} vs {}, steps {} vs {}", row["name"], fast.work, generic.work, fast.receipt.retained_capacity_bytes, 
🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🏃️runtime/📦️instances/🔁️cleanup-turns/🦀️.rs:118: eprintln!("[DEBUG] live-cleanup stall fault progress={:?} stage={} credit_us={credit_us}", job.progress, semio_plugin_reactor_app::LAST_MAINTENANCE_ST
🛍️products/💻️os/🔨️modules/🔌️plugin/👷️job/📨️emission/🏛️host/🧪️tests/🦀️.rs:50: eprintln!("[DEBUG] {name} turns {turns} work {spent}")
🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🔀️post-turn-relay/🔌️plugin-instance-handle/📦️operation.rs:112: eprintln!("[DEBUG] guest relay phase={phase} cause={cause} primary={:?} receipt={receipt:?} context={context:?} work={work:?}",text(error.primary.mess
🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🔀️post-turn-relay/🔌️plugin-instance-handle/🦀️.rs:53: eprintln!("[DEBUG] cold job={kind} action={} iteration={occurrences} epoch={epoch:?} loan={} execution={} frozen={} header={} returning={} draining={}
🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🔁️poll/🎛️session/🦀️.rs:136: let _=writeln!(std::io::stderr().lock(),"[DEBUG] MCP Poll handoff elapsed_ms={} step={} status={status:?} stage={} delivered={} admitted={} returned={
🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🔁️poll/🎛️session/🦀️.rs:220: let _=writeln!(std::io::stderr().lock(),"[DEBUG] MCP Poll acknowledgment phase={:?} kind={} last_receipt={:?} grant={:?} work={} control_copy={} await
🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🔁️poll/🎛️session/🦀️.rs:221: let _=writeln!(std::io::stderr().lock(),"[DEBUG] MCP Poll acknowledgment callback not entered dispatched={:?}",result.as_ref().ok())
🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🔁️poll/🎛️session/🦀️.rs:296: let _=writeln!(std::io::stderr().lock(),"[DEBUG] MCP Poll elapsed_ms={} step={} stage={stage}->{} status={status:?} issued_origins={} request={:?} gue
🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🔁️poll/🎛️session/🦀️.rs:304: let _=writeln!(std::io::stderr().lock(),"[DEBUG] MCP Poll failure service refused at {:?}: {error:?}",self.failure_step)
🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🔁️poll/🎛️session/🦀️.rs:401: let _=writeln!(std::io::stderr().lock(),"[DEBUG] MCP Poll cleanup elapsed_ms={} step={} status={status:?} phase={} stage={} failure_service={:?}",trac
🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🔔️wake/📃️policy/📥️operation/🪙️guest/🧪️tests/issued-origin.rs:92: eprintln!("[DEBUG] issuer lookup entries={len} funded_probes={paid_probes} work={charged_work} full_scan_probes={}",len*law["cases"].as_array().unwrap
🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🧭️routers/📮️plugin-call/🦀️.rs:229: eprintln!("[DEBUG] guest relay phase=receive primary={:?}", &message[..message.floor_char_boundary(256)])
🛍️products/💻️os/🔨️modules/🔌️plugin/🗃️document/📨️envelope-decode-and-ingress/🦀️.rs:204: eprintln!("[DEBUG] a2 drive {n} state[{state}] grant={grant:?} fuel={} result={:?}", cx.fuel_remaining(), result.as_ref().map_err(|_| "err"))
🛍️products/💻️os/🔨️modules/🔌️plugin/🗃️document/📨️envelope-decode-and-ingress/🦀️.rs:279: eprintln!("[DEBUG] a2 outcome kind={kind} issued={issued:?} progress={progress:?}")
🛍️products/💻️os/🔨️modules/🏪️store/⚙️engine/📥️lifted/🏪️store/🌱️runtime-seed-construction-and-owned-close/🦀️.rs:137: eprintln!("[DEBUG] store construct history {} catalog+cursor {} revision {} seed {} tail {}", debug_a as isize - debug_0 as isize, debug_b as isize - 
🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧷️actor-reservation/🎯️action-dispatch/🟦️.ts:106: console.log("[DEBUG] claude-clear dispatch", mutationCount, JSON.stringify(publication.commit), intent !== null)
🛍️products/💻️os/🔨️modules/🏪️store/📦️codec/🧬️owned-schema/📄️decode-page-state-and-authority/🦀️.rs:363: eprintln!("[DEBUG] a2 decode {what} n={n} value={value}")
🛍️products/💻️os/🔨️modules/🏪️store/🕰️history/🏁️replay/🦀️.rs:189: eprintln!("[DEBUG] History publication reacquired its original outbox slot")
🛍️products/💻️os/🔨️modules/🏪️store/🚪️io/💾️binary/🌱️genesis/🦀️.rs:27: eprintln!("[DEBUG] a2 genesis n={n} relative={} extent_end={} fuel={} fuel_exhausted={} deadline_exceeded={}", self.relative, self.token.end.saturatin
🛍️products/💻️os/🔨️modules/🏪️store/🧩️composition/📨️emission/🧳️receiving/🦀️.rs:68: eprintln!("[DEBUG] member-batch zero progress: work={maximum_work_units} demand={d:?} grant={grant:?}")
🛍️products/💻️os/🔨️modules/🏪️store/🧵️operation-wire/🧳️replacement/⚖️canonical/🦀️.rs:49: eprintln!("[DEBUG] a1 payload_len={} wire_len={} pack_value={} offset={}\n encoded={:?}\n wire={:?}",encoder.payload_len()?,wire.len(),self.pack_value
🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/⚖️laws/🧰️effect/🦀️.rs:32: eprintln!("[DEBUG] refused loan={loan} heap=({},{})",heap.requested_bytes,heap.released_bytes)
🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/⚖️laws/🧰️effect/🦀️.rs:35: eprintln!("[DEBUG] ladder exhausted ceiling={ceiling} progress={:?}",cx.retained_progress())
🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/📤️publication/🧵️work/🧪️tests/🦀️.rs:31: eprintln!("[DEBUG] pub session close stalled g={g:?} q={:?}",(session.next_close_copy_byte_demand(),session.next_close_capacity_byte_demand(64),sessio
🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/📥️evaluation/🧪️tests/🦀️.rs:24: eprintln!("[DEBUG] receiver close turn={turn} p={p:?} d={d:?} fuel={}",issuer.fuel_remaining())
🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/📥️evaluation-source/🔎️read/🧪️tests/🦀️.rs:93: eprintln!("[DEBUG] ctor refused {} d={d:?} grant={grant:?} fuel={}",match e{FlowSnapshotIntakeFailure::Original{failure,..}=>format!("{failure:?}"),_=
🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/📥️evaluation-source/🔣️receive/🦀️.rs:33: eprintln!("[DEBUG] receive_effect unfit d={d:?} grant={:?} yield={}",cx.retained_grant(),cx.should_yield())
🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/📥️evaluation-source/🔣️receive/🦀️.rs:35: eprintln!("[DEBUG] receive_effect ran={ran} done={} grant={:?} fuel={}",match &done{Some(NativeReceivingEffectPoll::Complete(_))=>"complete",Some(Nati
🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/📥️evaluation-source/🔣️receive/🧪️laws/🦀️.rs:25: eprintln!("[DEBUG] json index={index} d={demand:?} ready={} receipt={:?} fuel={}",field.ready(),caller.receipt(),caller.fuel_remaining())
🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/📥️evaluation-source/🧵️pipeline/🧪️tests/🎯️target.rs:19: eprintln!("[DEBUG] refused loan={loan} heap=({},{})",heap.requested_bytes,heap.released_bytes)
🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/📥️evaluation-source/🧵️pipeline/🧪️tests/🎯️target.rs:22: eprintln!("[DEBUG] ladder exhausted ceiling={ceiling} progress={:?}",cx.retained_progress())
🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/📥️evaluation-source/🧵️pipeline/🧪️tests/🎯️target.rs:59: eprintln!("[DEBUG] pipeline matched={matched} unchanged={unchanged} no_failure={no_failure} cpu={cpu} quoted={quoted} completed={completed} turns={tur
🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/📥️evaluation-source/🧵️work/🧪️tests/⏱️opportunity/🦀️.rs:11: eprintln!("[DEBUG] close {} step={step} orig={} empty={} d={:?} fuel={} grant={g:?}",std::any::type_name::<T>(),original.is_some(),retirement.is_empty
🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/📥️evaluation-source/🧵️work/🧪️tests/⏱️opportunity/🦀️.rs:30: eprintln!("[DEBUG] work close step={step} d={:?} fuel={} grant={g:?} receipt={:?}",seen_work.get(),caller.fuel_remaining(),caller.receipt())
🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/📥️preview/🧪️tests/🦀️.rs:55: eprintln!("[DEBUG] preview session close turn={turn} p={progress:?} q={:?} fuel={}",(session.next_close_copy_byte_demand(),session.next_close_capacity
🛍️products/💻️os/🔨️modules/🌉️mcp/🗿️artifact/🧪️tests/⏱️export-cancellation/🦀️.rs:70: eprintln!("[DEBUG] {} returned request cancellation before worker settlement", row["id"])
🔨️modules/🧵️job/⏱️context/🎟️source/🦀️.rs:153: eprintln!("[DEBUG] source pinned native={} {}",self.native_sources_pending(),self.original.as_ref().map_or(String::new(),|source|source.get().returns.
🔨️modules/🧵️job/⏱️context/🎟️source/🦀️.rs:155: eprintln!("[DEBUG] source grant denies demand={:?} grant={:?}",demand,effect.grant())
🔨️modules/🎭️actor/🎟️retained-turn/🎟️context/🦀️.rs:122: eprintln!("[DEBUG] close_inner denied fuel={} required={required} demand={demand:?} grant={grant:?}",budget.fuel)
🔨️modules/🎭️actor/🎟️retained-turn/🎟️context/🦀️.rs:125: eprintln!("[DEBUG] close_inner source turn none")
🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧪️tests/🧭️agree.ts:115: console.log("[DEBUG]",m.name,r.files.manifestHex().slice(0,8),JSON.stringify(inb),JSON.stringify(r.cursors),r.queue.size)
```

Tail-form removals (statement inside `{...}` or match arm; only the macro call removed, braces kept, match arms became `{}`):

- `🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🎟️context/🌉️call/🦀️.rs:190` (`eprintln!("[DEBUG] close_step zero ...")` inside `if n<5||...{}`; the `COUNT` static and `fetch_add` are kept for side effects)
- `🛍️products/💻️os/🔨️modules/🔌️plugin/🏛️ownership/⚠️failure/🦀️.rs:58, 95, 118` (`eprintln!("[DEBUG] l5d7 ...")` inside `if ...{}`; the `l5d7_*` bindings are now unused and left for a follow-up)
- `🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🔀️post-turn-relay/🔌️plugin-instance-handle/📦️operation.rs:116, 118` (match arms `=>eprintln!("[DEBUG] guest relay ...")` became `=>{}`)
- `🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🔀️post-turn-relay/🔌️plugin-instance-handle/📦️operation.rs`: the env-gated `fn trace_refusal` (with its nested `report`/`text` helpers) and its six call sites (`run_from`, `run_bytes_from`, `close_contents`, `close_source`, `retire.run`, `retire.cleanup`) removed; the `.inspect_err(...)` adapters were dropped, results pass through unchanged.
- `🔨️modules/🔌️plugin/...` etc. none further.

TS:

- `🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧪️tests/🧭️agree.ts`: removed the `console.log("[DEBUG]", ...)` in the row loop and the `if(!(globalThis as any).__dbg){...}` probe block (it only set a flag and computed unused values).
- `journal-memory`, `owner-discovery`, `wave-prime` `[DEBUG]` traces were already gone when I checked (no hits).

## Framework: skipped (with reasons)

- `🔨️modules/🧵️job/⏱️context/🦀️.rs:737` `dbg_post_take` and `DBG_POST` / `DBG_POST_ON`, plus `🔨️modules/🧵️job/📬️outcome/🪙️budget/🦀️.rs:44` `debug_claims`: a trace instrument. It is consumed by the test `🧪️plugin/🧪️tests/🧪️time-travel-part-1/✅️acceptance-blocked-review-and-long-history/🦀️.rs:323-326`. Removing it changes a `pub` static API in the job crate and a test; not done, needs a follow-up.
- `🛍️products/💻️os/🔨️modules/🏪️store/⚙️engine/📥️lifted/🏪️store/🧯️close-host-drop-and-pair-merge/🦀️.rs:31`: a `/// [DEBUG]` doc comment, documentation rather than a trace. Kept.
- `🛍️products/🦑️repo/.../🤝️shared-worktree/🔁️replica/📍️relocate/🧪️tests/🟦️.ts:137` and `🧲️adopt/🧪️tests/🟦️.ts:225`: `throw Error("[DEBUG] injected crash ...")` matched by tests (`rejects.toThrow("injected crash")`). Kept as fault markers.
- `🛍️products/📓️print/🧪️tests/🧩️frame-junctions/🟦️.ts:172`, `docstring-and-debug-census`, `source-census` fixtures: tests asserting the convention. Kept.
- Once-only statics (`SEEN`, `N`) that guarded removed traces remain in place (their side effect is kept). Follow-up cleanup candidates.
- `dbg_post_take`-style `[DEBUG]` strings in `wasip2 ... log("debug", ...)` and `[DEBUG] shell node-graph fit` probe: not found in the current tree (already removed by peers) or left as external contract; not touched.


## Cargo verification

- `semio-s-artifact-fem-3d-editor-visual-job` (`cargo test --no-run`): Finished, 0 errors. Covers the unit and settle test edits.
- `semio-s-artifact-fem-3d-scene` (scene unit test edit): not compiled.
- 24 touched framework packages, `cargo check --tests` run sequentially (`🗑️generated/debugsweep/check-summary.txt`):
  - OK (13): actor-retained-context, flow-host-read, flow-host, store-engine, store-owned-schema-decode, store-engine-replay, store-text-io, store-composition, plugin-time-travel, plugin-host-post-turn-relay, plugin-host-poll-session, plugin-host-wake, plugin-document-media.
  - Rerun after disk-full errors, all OK (`rerun-summary.txt`): plugin-actor-input, plugin-runtime-instances, plugin-host-configuration.
  - FAIL (8), errors all in upstream or peer code, none in lines I edited: job-context (`🛬️receiving/🧪️tests`, closure arity), os-mcp (`plugin-capability-routing` test, mismatched delimiter), flow-host-laws (dependency `semio-os-infinite-world-model` lib), flow-host-source (display and seeds tests), store-operation-wire and plugin-reactor-context (`value/control/contract/source-turn` and `trace/memory` upstream type errors), plugin (upstream), plugin-host-routers (`LocalizedLabel: From<&str>`).
  - The 8 failing packages still need a rerun once the peer work they depend on is fixed.

## Status

NOT READY: 8 of 24 framework packages fail to compile because of peer in-flight code upstream (listed above); none of the errors are in lines edited for this sweep. Scene crate not compiled.
