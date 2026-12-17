# Leftover debugging before landing (Dec 13)

Read-only scan. No builds, no tests, no sources changed. Scope: live Puzzle plugin (without 🤖️generated), framework replication retained, framework value, framework pack and job, plus staged ready/m3d13-final, ready/engine-crates, 🗑️generated/m2d13s7-*, and 🗑️generated/m5d12-pkgx. Skipped 🗑️generated/s14 as asked. Raw hits: 🗑️generated/leftover-raw-pattern.txt.

## Counts

- Debug macros and env reads and ignores (eprintln, println, dbg, todo, unimplemented, #[ignore], turn_state, env::var): 60 hits. dbg!, todo! and unimplemented! have 0 hits. By location: live Puzzle 29, live framework 24, staged 7.
- Classified: product-side 10 hits (4 env-gated traces, 3 CLI output, 1 proc-macro env read, 2 staged turn_state helpers), test code 35, test harness (testkit) 4, benchmark-style prints in test code 7, fixture env toggles in test code 4. Unsure: the two staged turn_state helpers. The #[ignore] without a reason is resolved, see Corrections.
- Absolute paths in .rs or .toml that would land: 205 lines in 3 staged TOML files (ready/m3d13-final.Cargo.toml 42, 🗑️generated/m5d12-pkgx/Cargo.toml 87, 🗑️generated/m2d13s7-pkg/Cargo.toml 76), plus 15 doc-comment lines containing ticket paths (4 live Puzzle, 11 framework). Of the 15, 8 are product docs and 7 are test docs.
- Comments inside function bodies: 0 in the Puzzle retained folder and 0 in the framework replication retained folder. Elsewhere: 33 lines, see below.

## Corrections (Dec 13, after the owners' answers)

- The `[TRACE]` lines in 🧵️job/⏱️context/🦀️.rs:312 and :318 belong to the FEM and XLSX tickets (receiving-admission-stall-2026-12-08.md, receiving-gate-mystery.md explain how to read them). They stay.
- The 8 doc comments with ticket paths stay as they are. CLAUDE.md asks for links to related resources in docstrings.
- The `[TRACE] receiving exit=` at 🛬️owned/🦀️.rs:47 and its gate at :241 are staged by another agent (import-ceiling-dec12.md says so). Not removed.
- The 5D testkit prints (🧰️testkit/🦀️.rs :360, :369, :378) are committed in HEAD (commit 4061a9d158a, another ticket), and GET-PROCESS debug-residue.md lists them. Not ours, so not removed.
- The list-editor print (🪜️list-editor/🧪️tests/🦀️.rs:344) is ours: the folder was built under the PUZZLE-PLUGIN-PERFORMANCE ticket (retained2d-5 to retained2d-8). Its removal, including the `controlled` counter that only fed it, is prepared in T/ready/cleanup-dec13/ (copy list-editor-tests.rs, base md5 in land-cleanup.bases, script land-cleanup.sh). Not landed.
- The `#[ignore]` at puzzle 5d 🧠️precompute/🪣️fill/…/unit/🦀️.rs:274 is in HEAD. Its reason is in the doc comment above it (run deliberately after a planner change), so it is not a leftover. My earlier "without reason" was wrong.

## Product-code hits (after corrections)

1. framework/🧵️job/⏱️context/🦀️.rs:312 and :318 (`[TRACE]`): belong to the FEM and XLSX tickets, stay.
2. framework/🧵️job/⏱️context/🛬️owned/🦀️.rs:47 and :241: staged by another agent, not removed.
3. framework/🧵️job/👷️worker/🎟️authority/🦀️.rs:282: committed, stays.
4. Puzzle 🏭️bridge/🦀️.rs:46, :51, :84: CLI usage and JSON output, intended.
5. framework/🌱️value/✨️derive/🚪️io/📝️text/📸️snapshot/🦀️.rs:26: CARGO_MANIFEST_DIR read in a derive, not tracing.
6. 🗑️generated/m2d13s7-pkg/engine.rs:318 and m2d13s7-wip/engine.rs:318: `turn_state`, left to its owners.
7. Doc comments with ticket paths (8 product lines): stay, by the CLAUDE.md rule.
8. Staged TOML absolute paths: left to the owners (a19bcb, a728, a26ca).
9. Explanatory comments inside product function bodies (pack/🔌️io :60–64, job/🏭️construction :274–275, :310–311): committed in HEAD, stay. Puzzle 🎟️session :56 is a module-level line, not in a function.

## Per-hit table (60 pattern hits, plus the framework trace in 🛬️owned)

| Path | Line | Content (cut) | Judgement |
|---|---|---|---|
| PUZZLE/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️selection-scale/🦀️.rs | 133 | `eprintln!("b46.panelBody objects={objects} firstRowPresent={rows} continuation={paged} stampsTotal={stamp` | test code |
| PUZZLE/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎟️session/🧪️tests/🔬️unit/🦀️.rs | 103 | `println!("[wave-P sizes] slot={slot} state={state} collision={collision} app={app} row={}", slot * PUZZLE` | test code |
| PUZZLE/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️mutation-latency/🦀️.rs | 17 | `eprintln!("b44.native {row}");` | test code: benchmark-style print, leftover candidate |
| PUZZLE/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️mutation-latency/🦀️.rs | 113 | `eprintln!("b44.emit objects={} deleteOperations={} removed={first}", large.objects.len(), delete_operatio` | test code: benchmark-style print, leftover candidate |
| PUZZLE/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️mutation-latency/🦀️.rs | 135 | `eprintln!("b44.turns small={small_objects}objects/{small}turns large={large_objects}objects/{large}turns"` | test code: benchmark-style print, leftover candidate |
| PUZZLE/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️mutation-latency/🦀️.rs | 342 | `println!("{small}\n{nakagin}");` | test code: benchmark-style print, leftover candidate |
| PUZZLE/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🕹️roster-and-read-laws/🦀️.rs | 93 | `eprintln!("local interaction read {request_id} turns={turns} bytes={}", capture.len());` | test code |
| PUZZLE/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/💡️suggestion-and-scene-laws/🦀️.rs | 312 | `eprintln!(` | test code |
| PUZZLE/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/💡️suggestion-and-scene-laws/🦀️.rs | 322 | `eprintln!("nakagin lane paging: {}", census.lanes.iter().map(/lane/ format!("{}={}leaves@depth{}", lane.k` | test code |
| PUZZLE/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️example-switch/🦀️.rs | 136 | `eprintln!("Nakagin world-3d surface presented {} nodes (cap {}) {}", census.nodes, semio_ui_contract::UI_` | test code |
| PUZZLE/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🍞️geometry-cache-and-step-budget-laws/🦀️.rs | 101 | `println!("[wave-P sizes] slot={slot} state={state} collision={collision} app={app} row={}", slot * PUZZLE` | test code |
| PUZZLE/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🧪️tests/🔬️committed-fixtures/🦀️.rs | 66 | `let write = std::env::var("SEMIO_PUZZLE3D_WRITE_FIXTURES").ok().as_deref() == Some("1");` | test code: fixture writer env toggle |
| PUZZLE/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🧪️tests/🧪️selection-time-travel/🦀️.rs | 101 | `let write = std::env::var("SEMIO_PUZZLE3D_WRITE_FIXTURES").ok().as_deref() == Some("1");` | test code: fixture writer env toggle |
| PUZZLE/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🧳️retained/🧪️tests/🔬️strict/🦀️.rs | 56 | `println!("[turns] {id}@{body}: decision {decided} inverse {inverted}");` | test code |
| PUZZLE/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🧳️retained/🧪️tests/🔬️strict/📏️work.rs | 31 | `if w>work{at=format!("decision {}",run.prep.as_ref().unwrap().turn_state())}` | test code |
| PUZZLE/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🧳️retained/🧪️tests/🔬️strict/📏️work.rs | 44 | `if w>work{at=format!("inverse {}",run.prep.as_ref().unwrap().turn_state())}` | test code |
| PUZZLE/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🧳️retained/🧪️tests/🦀️.rs | 70 | `let state=self.prep().turn_state();` | test code |
| PUZZLE/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🧳️retained/🧪️tests/🦀️.rs | 96 | `let state=self.prep().turn_state();` | test code |
| PUZZLE/🗿️artifacts/🖐️5d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🧰️testkit/🦀️.rs | 360 | `eprintln!("{action} settled turn={turn} ms={} census={} pages={lanes:?} fault={fault:?}", started.elapsed` | test harness output (testkit): leftover candidate |
| PUZZLE/🗿️artifacts/🖐️5d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🧰️testkit/🦀️.rs | 369 | `eprintln!("{action} FAULT page operation={} turn={turn} ms={} census={} pages={lanes:?} fault={}", page.t` | test harness output (testkit): leftover candidate |
| PUZZLE/🗿️artifacts/🖐️5d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🧰️testkit/🦀️.rs | 378 | `eprintln!("{action} turn={turn} ms={} total={} window={} pages={lanes:?} pending={}", started.elapsed().a` | test harness output (testkit): leftover candidate |
| PUZZLE/🗿️artifacts/🖐️5d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧠️precompute/🪣️fill/🧪️tests/🔬️unit/🦀️.rs | 274 | `#[ignore]` | test code: #[ignore] without reason: unsure |
| PUZZLE/🗿️artifacts/🖐️5d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🧪️tests/🧪️selection-time-travel/🦀️.rs | 105 | `let write = std::env::var("SEMIO_PUZZLE5D_WRITE_FIXTURES").ok().as_deref() == Some("1");` | test code: fixture writer env toggle |
| PUZZLE/🗿️artifacts/🖐️5d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🧪️tests/🔬️committed-fixtures/🦀️.rs | 67 | `let write = std::env::var("SEMIO_PUZZLE5D_WRITE_FIXTURES").ok().as_deref() == Some("1");` | test code: fixture writer env toggle |
| PUZZLE/🗿️artifacts/🖐️5d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📝️text/📸️snapshot/🧪️tests/🔬️unit/🦀️.rs | 62 | `#[ignore = "maintainer: regenerates capsule-dream 📄️document.json from the dsl fixture"]` | test code: #[ignore] with reason |
| PUZZLE/🗿️artifacts/🖐️5d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📝️text/📸️snapshot/🧪️tests/🔬️unit/🦀️.rs | 76 | `#[ignore = "maintainer: regenerates concrete-forest 📄️document.json from the dsl fixture"]` | test code: #[ignore] with reason |
| PUZZLE/🏭️bridge/🦀️.rs | 46 | `eprintln!("usage: list-mutations <artifact> <standard> <subset> [<surface>]");` | product: CLI usage/output (intended) |
| PUZZLE/🏭️bridge/🦀️.rs | 51 | `eprintln!("this bridge does not answer {command} {artifact} {standard} {subset} {surface}");` | product: CLI usage/output (intended) |
| PUZZLE/🏭️bridge/🦀️.rs | 84 | `println!("{}", semio_framework_pack_json::to_string(&out));` | product: CLI usage/output (intended) |
| 🧰️framework/🔨️modules/📡️replication/🎮️mutation/🧳️retained/🔺️diff/🫴️receiving/🧪️tests/same-source-cases.rs | 5 | `pub(super) fn observe_close(poll:&semio_framework_value_native_owned::native_decoding::NativeReceivingEff` | test code |
| 🧰️framework/🔨️modules/📡️replication/🎮️mutation/🧳️retained/🔺️diff/🫴️receiving/🧪️tests/same-source.rs | 422 | `if let Err(failure) = &result { eprintln!("same-source close failed before authority retirement: {failure` | test code |
| 🧰️framework/🔨️modules/📡️replication/🎮️mutation/🧳️retained/🪡️field/🟰️change/🧪️tests/🦀️.rs | 28 | `#[ignore = "array child producer is not yet available upstream (UnsupportedOwner)"]` | test code: #[ignore] with reason |
| 🧰️framework/🔨️modules/📡️replication/🎮️mutation/🧳️retained/🪜️list-editor/🧪️tests/🦀️.rs | 344 | `eprintln!("alias rows needing the original controller: {controlled}");` | test code |
| 🧰️framework/🔨️modules/🌱️value/📋️list/🔗️persistent/♻️retire/🧪️tests/🦀️.rs | 11 | `if trace{println!("step {steps}: copy={copy} cap={capacity} rel={release} depth={depth} -> {:?}",step.pro` | test code |
| 🧰️framework/🔨️modules/🌱️value/💾️resident/🧪️tests/💾️resident/🦀️.rs | 245 | `eprintln!(` | test code |
| 🧰️framework/🔨️modules/🌱️value/💾️resident/🧪️tests/💾️resident/🦀️.rs | 469 | `eprintln!("resident first-access root={after_root} first={} second={} layouts={events:?}", after_first - ` | test code |
| 🧰️framework/🔨️modules/🌱️value/📸️snapshot/👁️read/🪜️staging/🧪️tests/handback.rs | 100 | `println!("pair source admission copy bytes: {}",Pair::receive_demand().copy_bytes);` | test code |
| 🧰️framework/🔨️modules/🌱️value/🛫️encode/♻️retirement/🧪️tests/🦀️.rs | 105 | `#[ignore = "recorded Source quotes run through prepare_source_allocation, which this law does not drive y` | test code: #[ignore] with reason |
| 🧰️framework/🔨️modules/🌱️value/✨️derive/🚪️io/📝️text/📸️snapshot/🦀️.rs | 26 | `let manifest = std::env::var_os("CARGO_MANIFEST_DIR").ok_or_else(// syn::Error::new(path.span(), "source ` | product (proc-macro env read, not tracing) |
| 🧰️framework/🔨️modules/🎒️pack/📐️format/🧪️tests/🔬️retained-pack-catalog-laws/🦀️.rs | 450 | `eprintln!("retained-pack-catalog page-crossing-offset={position} scalar={} independent-pack-file=true all` | test code |
| 🧰️framework/🔨️modules/🎒️pack/🌱️value/🧪️tests/🔬️unit/🦀️.rs | 834 | `eprintln!("STEP {label} {}: largest step of 64 units {best} us in {where_}, most units spent {spent}, who` | test code |
| 🧰️framework/🔨️modules/🎒️pack/🌱️value/🛬️decode/🧪️tests/🔬️unit/🦀️.rs | 150 | `eprintln!("retained-value partial-roots=0,1,2 subexact-preserved=true logical-frame-bound={} exact-releas` | test code |
| 🧰️framework/🔨️modules/🎒️pack/🌱️intrinsic/🎮️retained/🧪️tests/🦀️.rs | 193 | `eprintln!("MEASURE wire={} items={items} copiedBytes={copied} steps={steps} perNodeItems={}",bytes.len(),` | test code: benchmark-style print, leftover candidate |
| 🧰️framework/🔨️modules/🎒️pack/🌱️intrinsic/🎮️retained/🧪️tests/🦀️.rs | 221 | `let(items,copied,_,output,mut cursor)=paid_parse(&bytes);eprintln!("MEASURE text wire={} text={text_bytes` | test code: benchmark-style print, leftover candidate |
| 🧰️framework/🔨️modules/🎒️pack/🌱️intrinsic/🎮️retained/🧪️tests/🦀️.rs | 222 | `assert_eq!(output,value);close(&mut cursor);let retired=paid_retirement(output);eprintln!("MEASURE text r` | test code: benchmark-style print, leftover candidate |
| 🧰️framework/🔨️modules/🎒️pack/🔤️json/🛫️encode/🧭️tree/🧪️tests/🦀️.rs | 48 | `assert_eq!(output,expected.as_bytes());eprintln!("{items} paid cursor items for 16 nested nodes");assert!` | test code |
| 🧰️framework/🔨️modules/🧵️job/⏱️context/🦀️.rs | 312 | `self.note_silent_gate("receiving:adaptive-work-zero",None);if runtime_diagnostics_enabled(){eprintln!("[T` | product: env-gated perf trace (runtime_diagnostics_enabled): unsure if it lands |
| 🧰️framework/🔨️modules/🧵️job/⏱️context/🦀️.rs | 318 | `if matches!(result,Ok(false)){let found=if runtime_diagnostics_enabled(){Some(Self::silent_gate_text())}e` | product: env-gated perf trace (runtime_diagnostics_enabled): unsure if it lands |
| 🧰️framework/🔨️modules/🧵️job/⏱️context/🛬️owned/🦀️.rs | 47 | `eprintln!("[TRACE] receiving exit={exit} admitted={:?} exact={} quote={:?} quantum={:?} plan_quantum={qua` | product: env-gated perf trace (runtime_diagnostics_enabled): unsure if it lands |
| 🧰️framework/🔨️modules/🧵️job/🔎️reconcile/🧪️tests/🔬️contract/🦀️.rs | 24 | `println!("job-reconcile-contract: shared Rust vectors={}", fixture["cases"].as_array().unwrap().len());` | test code |
| 🧰️framework/🔨️modules/🧵️job/⏱️context/🧪️testkit/🦀️.rs | 78 | `eprintln!("fixture initiating-event overdraw start={:?} current={:?} raw={:?} reserved={:?} spent={:?} ce` | test harness output (testkit): leftover candidate |
| 🧰️framework/🔨️modules/🧵️job/🏭️construction/🧪️tests/🦀️.rs | 181 | `#[ignore = "requires paid typed construction-frame recovery"]` | test code: #[ignore] with reason |
| 🧰️framework/🔨️modules/🧵️job/👷️worker/🎟️authority/🦀️.rs | 282 | `if semio_framework_trace::runtime_diagnostics_enabled(){eprintln!("worker quarantine at {site}/{}: {quara` | product: env-gated perf trace (runtime_diagnostics_enabled): unsure if it lands |
| .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PUZZLE-PLUGIN-WORKING-END-TO-END/🗑️generated/m2d13s7-tests/🔬️strict/📏️work.rs | 31 | `if w>work{at=format!("decision {}",run.prep.as_ref().unwrap().turn_state())}` | test code |
| .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PUZZLE-PLUGIN-WORKING-END-TO-END/🗑️generated/m2d13s7-tests/🔬️strict/📏️work.rs | 44 | `if w>work{at=format!("inverse {}",run.prep.as_ref().unwrap().turn_state())}` | test code |
| .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PUZZLE-PLUGIN-WORKING-END-TO-END/🗑️generated/m2d13s7-tests/🔬️strict/🦀️.rs | 56 | `println!("[turns] {id}@{body}: decision {decided} inverse {inverted}");` | test code |
| .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PUZZLE-PLUGIN-WORKING-END-TO-END/🗑️generated/m2d13s7-wip/engine.rs | 318 | `pub fn turn_state(&self)->String{format!("decision_phase={} inverse_phase={} k={} cursor={} scan={} cur={` | product-looking debug helper in staged engine: unsure |
| .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PUZZLE-PLUGIN-WORKING-END-TO-END/🗑️generated/m2d13s7-tests/🦀️.rs | 70 | `let state=self.prep().turn_state();` | test code |
| .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PUZZLE-PLUGIN-WORKING-END-TO-END/🗑️generated/m2d13s7-tests/🦀️.rs | 96 | `let state=self.prep().turn_state();` | test code |
| .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PUZZLE-PLUGIN-WORKING-END-TO-END/🗑️generated/m2d13s7-pkg/engine.rs | 318 | `pub fn turn_state(&self)->String{format!("decision_phase={} inverse_phase={} k={} cursor={} scan={} cur={` | product-looking debug helper in staged engine: unsure |
