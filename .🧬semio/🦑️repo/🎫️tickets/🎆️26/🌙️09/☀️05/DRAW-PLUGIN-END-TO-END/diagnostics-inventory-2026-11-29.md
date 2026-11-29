# 🔎️ Temporary Diagnostics Inventory (Draw ticket, read-only)

Date: 2026-11-29. Scope: `🧰️framework` and `✏️s/🔌️plugins/🖍️draw` (*.rs, *.ts). Method: grep on the working tree, `git show HEAD:<path>` for committed state, `git diff HEAD -U0` for uncommitted added lines. No files were changed except this report.

Abbreviations used below:
- `FW` = `🧰️framework/🔨️modules/🧵️job/`
- `FWP` = `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/`
- `DRAW` = `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/`
- Ticket reports are in this folder: `DRAW-PLUGIN-END-TO-END/`.

Ownership rule: OURS = symbol or text named in a report of this ticket folder. UNKNOWN OWNER = not named in any report of this folder, do NOT remove.

## Summary counts

| Class | Lines | Files | Status |
|---|---|---|---|
| zero_why / take_zero_reason / last_claim_reason / last_return_summary family and tags | 29 zero_why call or def lines, 2 take_zero_reason, 2 last_claim_reason, 1 last_return_summary | 8 | OURS, all in HEAD (committed) |
| `A2_OUT` env debug and `[DEBUG] a2` print | 2 | 1 | OURS, in HEAD |
| `[returned-pump]` prints and `static TURN` counters | 4 | 2 | OURS, uncommitted |
| `[TRACE]` harness print cited by report | 1 | 1 | OURS (by report), in HEAD |
| Uncommitted `[DEBUG]`/`TRACE-`/`console.*`/`eprintln!` lines, no report mention | 20 | 13 | UNKNOWN OWNER, do not remove |
| Pre-existing `[DEBUG]` and `[TRACE]` test prints, not named | about 70 `[DEBUG]` lines and about 200 `[TRACE]` files | many | UNKNOWN OWNER |
| Mentioned in reports but absent from source | 3 | - | stale references |

## 1. Our diagnostics (remove with the fix, see checklist)

### 1.1 zero_why family (all in HEAD, OURS per `second-replacement-admission-2026-11-27.md` and `second-replacement-admission-2026-11-28.md`)

Report 28 lists these explicitly: `zero_why`, `take_zero_reason`, `last_claim_reason`, `last_return_summary`, `claim=`/`zero=`/`return=`, and tags `ap:`, `pp:`, `sa:`, `aa:`, `as:`.

- `🧰️framework/🔨️modules/🎭️actor/🎟️retained-turn/🎟️context/📦️return/🦀️.rs:66`: `caller.refreshed_turn(business,|cx|Ok(cx.last_claim_reason()))` inside a panic message. Uses `last_claim_reason`. HEAD: yes.
- `FW👷️worker/🚪️session-admission/🦀️.rs:51` (`zero_why("session.admission enter")`), `:54` (`zero_why("sa:to_slot")`, `zero_why("sa:take_ready")`). HEAD: yes.
- `FW👷️worker/🎟️authority/🚪️admission/🦀️.rs:18-22` (`aa:bind`, `aa:prepared`, `aa:storage`, `aa:authority`). HEAD: yes.
- `FW⏱️context/🦀️.rs:597` `last_return_summary`, `:599` `last_claim_reason`, `:601` `zero_why` (wrapper), `:603` `take_zero_reason` (wrapper). HEAD: yes (lines 592-598 in HEAD). `take_zero_reason` and `last_return_summary` have no caller besides their definitions.
- `FW📬️outcome/⏸️continuation/🎟️source/🦀️.rs:77` (`claim_why`, sets `CLAIM_REASON`), `:80` (`zero_why`, sets `ZERO_REASON`), `:82` (`take_zero_reason`). HEAD: yes.
- `FW📬️outcome/⏸️continuation/🎟️origin/🦀️.rs` matching lines `35, 37, 38-39, 70-72` (`origin.admit closing_or_yield`, `origin.admit source_returning`, `prepare return_origin_not_admitted`, and others). HEAD: 7 matching lines.
- `FW📬️outcome/👷️worker/🦀️.rs:26-36` (`admit_step pending_return`, `admit_step gate`, `as:origin_body`, `admit_step origin_not_ready`, `as:fault_admit`, `as:builder`, `admit_step fault_copy_zero`). HEAD: 7 matching lines.
- `FWP👷️job/🚪️session/🦀️.rs:23-29` (`pp:gate`, `pp:bind`, `pp:cancel_alias`, `ap:enter`, `ap:prepare_false`, `ap:ack...`). HEAD: 4 matching lines.

Note: `claim=`/`zero=`/`return=` as print fields: no source line prints them any more. The report's `[DEBUG] store initializer admission zero ... zero=<chain>` print does not exist in source (grep for `admission zero` and `initializer admission` returns nothing). The chain is only produced by `take_zero_reason` and nobody prints it.

### 1.2 A2_OUT envelope debug (HEAD, OURS per `draw-native-tests-2026-11-28.md`)

- `FWP🗃️document/📨️envelope-decode-and-ingress/🦀️.rs:257`: `if std::env::var_os("A2_OUT").is_some() { ... }` block that prints the checked-out outcome. HEAD: yes. Report: "Proof needs one run with `A2_OUT=1`" (line 144).
- Same file `:182`: `if n < 6 || n % 5000 == 0 { eprintln!("[DEBUG] a2 driv...") }`. HEAD: yes. Report refers to `[DEBUG] a2 outcome` (line 152). Classed OURS by that reference.

### 1.3 returned-pump prints (UNCOMMITTED, OURS per `returned-read-pump-2026-11-29.md`)

- `DRAW🚪️io/📤️export/📦️owned/🧪️tests/🦀️.rs:93` `static TURN: AtomicUsize` and `:95` `eprintln!("[returned-pump:{law}] turn=... active=... count=... demand=... grant=... receipt=...")` guarded by `turn < 8 || turn % 20_000 == 0`. Uncommitted (`git show HEAD` has 0 `returned-pump` hits).
- `DRAW✏️editor/🎮️commands/📤️export-document/🧵️export/🧪️tests/🔬️unit/🦀️.rs:62` `static TURN` counter (same guard style). Uncommitted.
- Same file `:181` `eprintln!("[returned-pump] active={} count={} quote={quote:?} terminal_is_empty_work={}", ...)`. Uncommitted.

### 1.4 Test-harness trace cited by report (HEAD, OURS by reference)

- `DRAW✏️editor/🧪️tests/🔬️unit/🧩️harness/🦀️.rs:33` `eprintln!("[TRACE] Drawing live envelope load faulted: {:?}", ...)`. HEAD: yes. Cited in `draw-native-tests-2026-11-28.md:124`. Decide whether it is permanent test output or temporary before removal.

### 1.5 Mentioned in our reports but NOT present in source (stale references)

- `[close-trace]` lines: `io-viewer-2026-11-28.md:49`. Zero hits in source.
- `[DEBUG] store initializer admission zero ... zero=<chain>`: `second-replacement-admission-2026-11-27.md` and `-28.md`. Zero hits in source.
- `native-driver-2026-11-28.py` contains `A2_OUT` and `returned-pump` (a ticket script, not source). Keep as ticket input.

## 2. UNKNOWN OWNER (uncommitted, not named in any report of this folder): do not remove

Uncommitted added diagnostic lines (`git diff HEAD -U0`):

- `FW🎭️actor/...` (`🎟️retained-turn/🎟️context/🦀️.rs:122` `eprintln!("[DEBUG] close_inner denied ...")`, `:125` `eprintln!`-carrying `terminal_is_empty` branch). Close-path debug, not named. UNKNOWN OWNER.
- `FW🧵️job/👷️worker/🎟️authority/🦀️.rs:280-282`: `let quarantine=self.overruns.admit(verdict)` and `eprintln!("worker quarantine at {site}...")` gated by `runtime_diagnostics_enabled()`. UNKNOWN OWNER.
- `FWP⏪️time-travel/🗄️store-state/📬️finalize/🦀️.rs:15, 16, 28, 29, 59`: `[DEBUG] History finalization ...` eprintln. UNKNOWN OWNER.
- `FWP🏪️store/🕰️history/🏁️replay/🦀️.rs:189` `[DEBUG] History publication reacquired its original outbox slot`. UNKNOWN OWNER.
- `FWP🏪️store/🔁️replay/🛑️cancel/🦀️.rs:301` `[DEBUG] genesis retire failure: {failure:?}`. UNKNOWN OWNER.
- `FWP⚛️reactor/🎟️context/🌉️call/🦀️.rs:190` `static COUNT: AtomicU64` plus branch counter. UNKNOWN OWNER.
- `FWP🏛️ownership/⚠️failure/🦀️.rs:72` `[DEBUG] l5d4 debit_unposted refused ...`. UNKNOWN OWNER.
- `TRACE-WORST` / `TRACE-DEVIATION` eprintln in `🧰️framework/🔨️modules/🧊️3d/📐️brep/🛠️operations/🔀️boolean/🧪️tests/🔬️differential/🦀️.rs:264, 271`. UNKNOWN OWNER (3d/brep, not our area).
- TypeScript console output, uncommitted, UNKNOWN OWNER:
  - `🧰️framework/🛍️products/💻️os/🔨️modules/🖱️...shell-actions/🧭️input-funnel/🟦️.ts:201` `console.error(undeclared...)`.
  - `...🔌️plugin/📇️registry/📽️projection/🟦️.ts:384` `console.warn(...)`.
  - `...🧑‍💻dev/♻️activation/🌐️serve/🟦️.ts:76` `console.log('[dev] checking ...')`.
  - `...🧑‍💻dev/🧪️tests/🧪️time-travel/🟦️.ts:67` `onProgress: (_status, line) => console.log(line)`.
  - `...🎛️owned-execution/🧪️tests/📥️original-control/🟦️.ts:19, 30` `console.log("ready")` in test scripts.

Pre-existing, not named in reports, UNKNOWN OWNER (HEAD):
- `[DEBUG]` in draw: `DRAW✏️editor/🧪️tests/🔬️archive-load/🦀️.rs:36, 46`.
- `[DEBUG]` in framework: `FW⏱️context/🎟️source/🦀️.rs:153, 155` (`source pinned`, `clone grant`), `FW⏱️context/🦀️.rs:745` (`dbg_post_take`, a helper keyed by `DBG_POST`), `FWP⚛️reactor/🎟️context/🌉️call/📤️turn-output/🦀️.rs:202, 260`, `FWP⚛️reactor/🏃️runtime/📦️instances/🔁️cleanup-turns/🦀️.rs:118`, `FWP🖥️host/🔁️poll/🎛️session/🦀️.rs:136-406` (MCP poll stderr timing, 7 lines), `FWP🖥️host/🔀️post-turn-relay/...:53, 112`, `FWP🖥️host/🧭️routers/📮️plugin-call/🦀️.rs:229`, `FWP🏪️store/...📦️codec/...:363`, `FWP🌉️mcp/...⏱️export-cancellation/🦀️.rs:70`, `FWP🏪️store/🚪️io/💾️binary/🌱️genesis/🦀️.rs:27` (`static N` counter).
- `[TRACE]`: about 200 files across draw tests (`[TRACE] world translation agrees...` style test progress lines). Test convention, UNKNOWN OWNER as a family.

## 3. Removal checklist (OURS only)

Do these together with the fix that makes the stall/envelope/returned-pump work go green. Do not remove the UNKNOWN OWNER items.

1. zero_why family, HEAD-committed:
   - [ ] Delete every `StepContext::zero_why("...")` statement and the `;` / `if` wrapper around it at the sites in 1.1 (session-admission, authority/admission, origin, outcome/worker, plugin job session, envelope). Use `grep -n 'zero_why(' <file>` per file, check the `if` branches still compile.
   - [ ] Delete `StepContext::zero_why`, `StepContext::take_zero_reason`, `StepContext::last_return_summary`, `StepContext::last_claim_reason` (`⏱️context/🦀️.rs:597-603`).
   - [ ] Delete `pub fn zero_why`, `pub fn take_zero_reason`, `ZERO_REASON` thread-local, and `claim_why` plus `CLAIM_REASON` (`📬️outcome/⏸️continuation/🎟️source/🦀️.rs:77-82`). First `grep -rn 'claim_why\|claim_reason\|zero_why\|take_zero_reason' FW FWP` to confirm no other caller.
   - [ ] Fix `retained-turn/context/📦️return/🦀️.rs:66` panic message (remove the `last_claim_reason()` part).
2. A2_OUT:
   - [ ] Remove the `if std::env::var_os("A2_OUT")` block at `envelope-decode-and-ingress/🦀️.rs:257` and the `[DEBUG] a2 driv` eprintln at `:182`, after the envelope fault is root-caused (report 28 says proof needs one run with `A2_OUT=1`).
3. returned-pump (uncommitted, safe to revert these lines only):
   - [ ] `DRAW📦️owned/🧪️tests/🦀️.rs:93-95`: delete `static TURN` and the eprintln block.
   - [ ] `DRAW📤️export-document/🧵️export/🧪️tests/🔬️unit/🦀️.rs:62` and `:181`: delete the `static TURN` line and the `eprintln!("[returned-pump] ...")` line.
4. Test trace (decide, not automatic):
   - [ ] `DRAW🧪️tests/🔬️unit/🧩️harness/🦀️.rs:33` `[TRACE] Drawing live envelope load faulted`: remove only if the envelope fault is fixed and the report no longer needs it.
5. Report hygiene:
   - [ ] Drop stale references to `[close-trace]` (`io-viewer-2026-11-28.md`) and `[DEBUG] store initializer admission zero` (`second-replacement-admission-*.md`) when those are removed.

Verification after removal (when allowed to build, not done here): `grep -rn 'zero_why\|take_zero_reason\|last_claim_reason\|last_return_summary\|A2_OUT\|returned-pump' <FW> <FWP> <DRAW>` must return nothing.
