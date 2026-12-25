# Set 2

First pair at app channel 27. Content and checks; built only after every gate is green.

## Gates

- Gateway agent: `targets-check.sh` reports CHECK-OK (pick-target listing; view tool schemas change: regenerate the schema mirrors, rebuild the plugin models).
- Performance agent: 26 -> 27 applied to live and copy (head records, append-only saving are its content).

## Merge plan

One queue turn applies the steps in this order to the copy and builds nothing in between that needs a later step. `sync-mcp.py` comes first and never again: it copies whole live files, so a run after any script reverts that script's hunks wherever the live tree lacks them (view tools, job handle). A step enters only when its own check log is green; a red step is left out with everything that depends on it.

| # | Change | Owner | Apply | Needs | State |
|---|---|---|---|---|---|
| 1 | gateway files of `sync-list.txt`: data-loss guards, typed errors, load deadline and breaker, trap laws, content stamp, head courier in routing | reliability, gateway, perf | `sync-mcp.py` | 6, 7 (routing), 2 (exchange) | written, parse-checked; breaker, content stamp not compiled |
| 2 | data loss: storage never drops history | runtime | `runtime-guard/apply.py copy` | – | in the copy |
| 3 | grants renewed per command, pending slot retired | runtime | `runtime-lifetime/apply.py copy` | – | in the copy |
| 4 | preview answers the job's refusal | runtime | `runtime-refusal/apply.py copy` | – | in the copy |
| 5 | fold fixes and load-units law | perf, store | `load-units-run.py` | – | written; `head-check.sh` queued |
| 6 | head record, records, append-only saving | perf, store | `head-apply.py` | 5 | written; `head-check.sh` queued |
| 6b | guest and kernel halves of records, head and history digest (takes the revision arm whole, with the history `line` field) | perf | `records-apply.py` | 6, 10 for the `line` field | written; no check turn yet |
| 7 | folder storage: readback, compaction, lifted native storage | store | `storage-apply.py` | 6 | written; `storage-check.sh` |
| 8 | pick-target listing | gateway | `targets/apply.py copy` | 6 (same file `plugin-app-impl`, head first) | written; `targets-check.sh` queued; missing Cargo dependency reported |
| 9 | action-address rule | gateway | `action-address/apply.py` | 8 | written; same turn as 8 |
| 10 | job handle, history line in the revision | jobs | `job-handle.py <copy>` | 1 | written; `handle-check.sh` queued |
| 11 | checkout releases the viewer's pin | jobs (store rows) | `pin-release.py <copy>`, `pin-all.py <copy>` | 6, 7 | written; `pin-check.py`, `pin-all-check.py` queued |
| 11b | independent history-lines law and archive-admission law (published, the copy lacked file and mount) (its redo rows follow the present fold until the store changes it) | model agent | `history-lines-apply.py` | 11 (`pin-all-check.py` green) | written, not compiled |
| 12 | byte fields as base64, both directions | gateway, perf | files listed below | 1 | written, not compiled; no script yet |
| 13 | tree-target walk (guest) | gateway | none yet | 8 | live only; no script |
| 13b | a refused action keeps the plugin instance, with the editors refusal codes (required; guest change) | runtime | `runtime-preview-refusal/apply.py copy` | all above | written, not compiled |
| 14 | channel version 27 | perf | `apply-channel-bump.py` (live and copy) | all above | staged; last |

Files two scripts touch, with the order that holds: `artifact-history`, `artifact-app-frames`, `channel-port`, its quick tests and `history-tool-schemas` (1 then 10); the two `load-units-per-phase` files (5 then 6); the four files of `records-apply.py` (after 6); `plugin-app-impl` (6 then 8); `🎠️kernel/🦀️.rs` (both halves of 12, one unit).

Rehearsal: `python3 rehearse.py` (all orders) or `rehearse.py --quick` (planned order) on a clone of the copy; no build. It finds unapplied anchors, unparsable files, missing included files, undeclared crates and names nothing defines; it does not type-check.

## Checks

Whoever builds set 2 freezes it with `take-set.sh 2` and then runs only `node accept-set.mjs .cache/native-mcp/sets/2 <out folder>` (table in `<out>/acceptance.md`); the lines below say what it covers and what it does not (model laws).

- `take-set.sh 2`, `edit.mjs` without a refused call.
- The kept old model `.cache/native-mcp/kept-models/note-26-old` answers the typed "model too old" error with both versions.
- Laws with the real `note` guest, in the `live` profile with 300 s each (the unoptimised build runs the guest too slowly for the 60 s wall budget), inside a held turn: `python3 model-laws.py <set>/note/location.local-test.json <law …>` after `model-laws.py --build`.
- `history_verbs_run_as_guest_jobs_on_a_real_document` joins the same command once the jobs agent has changed its budget.

## Condition: a cancelled call must not wedge a document (found on set 1)

- Repeat live on set 2 the runtime agent's case (ticket `cancel-wedge`: five edits, `action_prepare` aborted by the client at 200 ms, 2000 ms and 5000 ms, an edit after each); every following edit must work.
- A second document must answer while and after the first one fails to load. One stdio server answers one request after the other, so it waits for the running call, which now ends within one load budget.
- Law with the real `note` guest, same `model-laws.py` command: `an_edit_after_a_cancelled_call_works_at_every_cancel_point`. Set `NATIVE_LAW_SECONDS=900` for it (twelve cancels, each followed by a reload).

## Action-address rule (gateway agent)

- Fault: `view_apply` of an app-level view verb (`setCamera`) answered INTERNAL, the guest's view session refused window kind `*`. Affects 53 of 100 editors (`count-view-actions.py`).
- Change: one rule `AppActionRegistry::addressed_action` used by action dispatch, preview and revision fill; unknown address is `action.address-unknown` → `NOT_FOUND`, naming the valid scopes.
- State: live tree, parse-checked; goes into the copy in the `targets-check.sh` turn (`action-address/apply.py`, restored on red). Needs a guest rebuild.

## Condition: a live instance keeps working (found on set 1, runtime agent)

- Gate: `runtime-lifetime` reports green (grants renewed per command, abandoned pending command retired). Its copy step `python3 "$T/runtime-lifetime/apply.py" copy` must run before the gateway build: `🔁️exchange-turns` in live already calls the new poll method.
- Acceptance on set 2: `node "$T/runtime-soak/soak.mjs" <out> <set>/gateway 200 3` with `SOAK_MODELS` and `SOAK_CATALOG` of the set: 200 acknowledged edits, none missing, the three new documents answer.

- The soak and kill run also fail when the held guest escrow of an instance differs after any command from its first reading (`SEMIO_ESCROW_TRACE`, `runtime-soak/escrow.mjs`): per-command renewal must not hide a leak.
- Cancel series: `node "$T/runtime-soak/series.mjs" <new folder> <set>/note/location.local-test.json <set>/catalog <set>/gateway` (prepare, invoke, undo, checkout x 12 delays x 5 rounds; long). After a checkout, `applied=false` is the known viewer-checkpoint fault and is not counted.

## Byte fields as base64, both directions (one entry, guest and host together, directly before the bump to 27)

- Guest → host (gateway agent, live, parse-checked, not compiled): `Effect::SendMessage.payload`.
  Files: `🔨️modules/🎠️kernel/🦀️.rs` (field + `mod octets_text` at the end; shared file with the other direction), `🔨️modules/🎠️kernel/📤️return/🔤️json/🎠️kernel/🦀️.rs`, `🔌️plugin/⚛️reactor/🎟️context/🌉️call/📤️turn-output/{🌀️turn-result.rs,🧪️tests/🧫️turn-result.json}`.
- Host → guest and `RequestOutcome` (performance agent): their files.
- Never take one side alone: a guest writing text and a host expecting an array (or the reverse) refuses every reply.
- Also in this entry: `🔨️modules/🌱️value/🧬️bytes/🦀️.rs` (`bytes::text`), `🔨️modules/🌱️value/✨️derive/⚙️expansion/🦀️.rs` (its native path), and both ends of the wgpu bridge (`contributions-and-effects/🟦️.ts`, its fixture and two tests, `🎠️kernel/⚡️effect/🟦️.ts`).

## Law: every end of a command leaves the channel usable

`every_ending_frees_the_one_command_slot` (native, over the real slot registries, 100 rounds per kind, corpus `command-endings.json`) and the model law `every_end_of_a_command_leaves_the_channel_usable` (5 rounds per kind in the acceptance run; refused, cancelled before and during, out of time, trapped and dropped through the head courier). A taken command slot answers `gateway.busy`.

## Acceptance time limits

| Step | Limit |
|---|---|
| model laws (program built beforehand by `model-laws.py --build` in a build turn) | 420 s |
| create, edit, history, view | 150 s |
| model of another channel | 60 s |
| 7-edit note opens | 90 s |
| checkout, revert, alternative, restart | 150 s |
| refused action, then an edit without a reload (runtime agent, required) | 90 s |
| undo and redo after a restart (middle edit taken back, after checkout, after alternative switch), a difference stops set 2 | 3 x 120 s |
| past edit survives save and reopen (`edit-past-law.mjs`) | 120 s |
| app-scope view verb | 60 s |
| content stamp after undo and redo | 90 s |
| 200-edit soak | 600 s |
| cancel series (4 operations, 4 delays, 1 round) | 240 s |
| kill during a save | 180 s |
| every promised law passed | 30 s |
| Sum of the limits | 44 min |

## Laws that must have passed

`set-2-laws.json` names every law promised here. `accept-set.mjs` runs the model laws itself and then requires for each name a `test … ok` or `law …: ok` line in a log under the ticket's generated folder or its out folder, newer than the set's gateway. A law that did not run counts as failed. The store laws (`the_history_lines_corpus_matches_the_store`, `random_history_lines_match_the_model`, package `semio-os-store-sync-tests-2`) and the gateway and schedule laws run in their check turns or `reliability-tests.sh`; whoever builds set 2 makes sure those turns have run on the set's state.

## Load budget and largest loadable document (runtime agent)

- Read and measured on set 1 (`load-budget.mjs`, note with 1 edit): a cold load is 139 commands of at most 4 turns each (10650 progress units), so the per-command refill renews it step by step; a load does not have to fit one budget. What must fit one budget (release and copy 536,870,912 bytes, items 4,194,304) is the single largest command, and the commands that carry the whole pair grow with the stored bytes.
- **Largest loadable document: not determined.** Set 1 reports no copy or release bytes per command, so no number is measured. Known floor from the soak: a note of 41 edits (stored pair about 19 KB) ran every command inside one budget.
- Acceptance on set 2: run the 200-edit soak with `SEMIO_ESCROW_TRACE=1`; it prints `command spent=[items, copy, release]` before every command. Then reopen that 200-edit note in a new gateway with the same variable. Record the largest copy and release figure and divide the budget by (figure / stored bytes) to state the largest document.

## Gateway scripts for the one integration turn (17:03, rehearsed, not compiled)

`sync-mcp.py` → `targets/apply.py copy` → `action-address/apply.py` → `tree-walk/apply.py` → `byte-payloads/apply.py`. Rehearsal: `python3 rehearse-fast.py`. The content stamp travels with the sync list. `targets-check.sh` is parked and not to be queued again.

## A refused action keeps the instance (runtime agent, `runtime-preview-refusal/apply.py copy`)

- Acceptance: a refused action, then an edit in under 10 s without a reload (`accept-set.mjs`, refusal by `deleteBlock {blockId: 'absent'}`).
- Laws (`semio-plugin-tests-12-2`): `every_refusal_kind_of_the_fixture_is_an_answer_or_ends_the_instance`, `a_hundred_refused_previews_in_a_row_keep_one_instance`, `refusals_leave_state_history_and_a_prepared_edit_as_they_were`; gateway codes: `guest_refusal_code_tests` in the channel port. The kinds are listed in `refusal-kinds.json` beside the documentless laws.

## Open point: `lib test` targets that do not compile (seen in integration check 1, not worked on for set 2)

`semio-framework-value`, `semio-framework-value-intrinsic`, `semio-framework-kernel-history`, `semio-framework-replication-format`, `semio-framework-replication-history`: their `lib test` targets miss `semio_framework_test_fixtures`, the derive attribute and more (about 250 errors). Their tests are built through companion test crates. A law that sits only in such a target never ran and has to move into the companion crate that runs it. The `--tests` round of the integration names only test crates known to compile.

## Runtime agent's acceptance, unattended (`sh runtime-soak/acceptance.sh <set folder> [soak reload kill series]`)

- Order: `soak` (200 edits, stops at the first edit not acknowledged, held-escrow law) → `reload` (cold load of that note, `budget` and `budget-soak` print the largest command and the document size one budget holds) → `kill` → `series`. Each has a wall limit (4 h, 1 h, 2 h, 6 h) and the next one runs even when one fails. Output in `runtime-soak/accept-<set>/`.

- Test phase, before the wave: the laws of `semio-plugin-interpreter-core-laws` and `semio-plugin-runtime-instances` must be green (interpreter change in `admit_memory_instruction`; every plugin runs on it).

- Lock files: a Cargo.toml change updates the root lock and `🌎️hub`, `🌎️hub/🧩️compositions/🪵️sourcing`, `…/📖️playbook/🧩️extensions/🌀️procedural` (`lock-check.mjs`, part of `verify-set2.py --check`). Open: 177 further locks of single plugin workspaces lack `semio-framework-trace` in `semio-plugin-instance-docs-envelope`, and live has the gap in all of them.

## Set 2 build night (2026-12-23)

- Known red, inherited, being explained (performance agent): `decode_turns::first_note_input_keeps_its_work_and_receipts_while_control_turns_stay_under_their_ceiling` (work 1476, expected 2180). By source comparison the decoder path of its fixture is the same in set 1 and the copy; not proven by a run on set 1. It does not block take-set 2. Every other red law counts.
- First set 2 note model refused every large input (`input admission returned an unframed refusal`): the per-call input loop lost a return claim when the 8 ms slice cut between claim and settle. Law: `an_input_call_cut_by_its_time_slice_is_taken_up_by_the_next`. Set 2 takes the corrected loop only if that law is green natively and note loads with it by 21:30.
- Unchecked: `semio-os-mcp-folder-pair`, `semio-os-mcp-guest-document-codec` until entered into the copy's `workspace.members` (`outside-members-apply.py`); the macro crates' tests (cargo's resolver panics).

## Not in set 2 on purpose

- Changes of other machines that live carries and the build copy does not (merge agent, coordinator's decision): `🧰️framework/📦️packages/🦀️rust/🦀️.rs` (g1-m11), store `…/lifted/🔄️sync/🦀️.rs`, channel-adapter and handle-contract (g1-m21), plugin-app-impl, actor socket-types and hub-link (g1-m18), plugin-exchange (g1-m01), staging actions (g1-m02), render `📥️staging/🧭️interaction` (g1-m21). They come with the final merge, when live is built as a whole.
- The guest input loop (`input-loop-apply.py`, with `input-slice-fix-apply.py`): `an_input_call_cut_by_its_time_slice_is_taken_up_by_the_next` stayed red natively; taken out of the copy.
- Note measured with a reused describe emitter (built 19:49 from the tree with the loop); before take-set 2 the emitter is built once from the frozen source and note is described again.

## Held-back files that differ between live and the copy

`held-back-ours.txt` (9 files): checked by diff, live is the intended state of all nine (editPast, the move to compiled-components, carried source, PeerPresence.label); none compiled from live.

## Order until take-set 2 (the slot stays held)

1. Note packed (corrected: loop out, reason of a refused input in) → tell the performance agent (measures), report the link's memory sample (`🗑️generated/integration/note-link-peak.txt`, 6 threads).
2. `probe-dirty.sh` (editors agent, queued behind the slot as pid 43403) runs as a command of this turn after the measurement; then end 43403. It builds, it must not change the copy.
3. Emitter built once from the frozen source, note described with it again (no stamp set by hand), during the measurement if it does not disturb the numbers.
4. `outside-members-apply.py` + their tests; `inbound-laws.sh rest`; test check; `run-laws.sh`; `fem-draw-solid/apply.py` (after the test check); members by head only if its law is green.
5. `verify-set2.py --check` (every hunk in the copy) and a list of what the copy holds that the plan does not name; then `take-set.sh 2`, `accept-set.mjs`.

## Parts in the build copy beyond the integration steps (2026-12-23 evening)

- Guest (in the second note): `runtime-admission-reason` (guest log and `host-apply.py`), `runtime-succession` v2 (`apply.py`), process members, `fem-draw-solid`; the input loop is OUT (`every_item_grant_returns_each_call…` red: "actor input changed its original Source or borrowed wire"; loop-less crate: the three long tests pass in 3 s, 0 s, 1 s).
- Gateway (host only): no per-command renewal (`no-renew-apply.py`; live keeps the call), `runtime-succession/host.py` v2, `load-stall-apply.py`, `head-reload-fix.py`, `head-on-load-apply.py` + its laws, `reload-trace-apply.py`, `outside-members-apply.py`. Not in: `load-line.py` (only if its check is green at the first try).
- Laws run tonight: succession guest 16/16, wasm32 check of reactor-context green.
