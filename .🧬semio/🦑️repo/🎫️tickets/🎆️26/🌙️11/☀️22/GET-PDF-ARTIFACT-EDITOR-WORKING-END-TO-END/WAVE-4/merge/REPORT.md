# W4-6: merging a 6 MB PDF kills the document actor

## 1. Why a refused import ends the actor

`R` = `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin`.

| Step | Where | Status |
|---|---|---|
| The import staging refuses the first chunk with the fault `file-import.envelope` | `🎠️kernel/🎞️media-jobs/🦀️.rs:736`, called from `R/🧵️instance/🧷️command-routes/📥️staging/🚦️actions/🦀️.rs:284` and `:391` | proved (read, and the console line) |
| `advance_manifest_step` answers a plain refusal as the input's own outcome only for `document.loading` and a refused action address; every other fault fails the whole turn | `R/⚛️reactor/🏃️runtime/🎞️command/📥️custody/🛂️manifest/🦀️.rs:375` | proved (read) |
| The failed turn is reported as `semantic` | `R/⚛️reactor/🎟️context/🌉️call/🎭️exports/🦀️.rs` (`failure`, `report_semantic`) | proved; console `[actor] original-turn.semantic file-import.envelope` |
| The bridge marks semantic turn errors terminal, the shard worker sets `actor.terminalPoll`, and every later turn throws `actor-poll.terminal` | `R/🌐️browser-bundle/🏗️materialization/🌉️component-bridge-source/🟦️.ts` (~331), `🧵️shard-worker-source/📨️message-handler/🟦️.ts:263-266`, `:118` | proved (read, and the console) |

**Fix** (`1-refused-import-keeps-the-editor.patch`): the three `file-import.*` codes join the codes settled as the input's outcome. The refusal is raised after `begin_dispatch` and spends nothing, so it meets the existing condition of `:375`. That it then settles cleanly is inferred, not run.

Still open by the same rule: any other fault or capacity error raised by a command turn still ends the actor. Reopening after a terminal actor is Note's.

## 2. Which limit the file hit

- The host sends a picked file as a data URL in chunks of 32 KiB; the guest staged at most 128 of them: **4,194,304 characters, a file of at most 3,145,707 bytes** (`media-jobs/🦀️.rs:643-647`). A 6 MB file needs about 244. Proved by reading.
- PDF's merge picker declares 16 MiB (`✍️authoring/🦀️.rs:20`, `:1706`), which this limit silently undercut.
- Opening a document goes through the document-load path, not this staging. **I did not trace whether merge could reuse it**; that would need the merge tool to take a byte loan instead of a data URL.
- **Change:** 768 chunks (24 MiB of text, files up to 18 MiB), so merge itself accepts the 6 MB file. Not run: the assembled data URL is one 8 MB string in the guest, above its 64 KiB contiguous guideline (the old limit already allowed 4 MB). Whether the merge then completes and saves is unproven; the store operations above 256 KiB of W4-5 may be the next thing it meets. W4-5 itself has another cause (a 1 MB attachment fits this staging).

## 3. The notice

- `file-import.envelope` now says the 18 MB limit, English and German (kernel notice tables and fixtures, in patch 1).
- The picker route drops the fault and shows "could not be opened as a document". `2-shared-host-names-the-refusal.patch` shows the fault's notice instead. It touches `📥️document-load-effects`, **which is Note's**.

## Patches

Base: live + `WAVE-4/integrated/wave4.patch`. Both apply without fuzz, alone and with `WAVE-4/speed`. Nothing is compiled or run.

## Test

`sweep-refused-import.ts` (ticket root): merge the 5 MB PDF, then edit and save; passes whether the merge succeeds or is refused, fails if the editor is dead. My run against 6265 timed out waiting for a browser place, so it has never executed. The staging fixture `a-run-longer-than-one-document-is-refused` now sends 769 chunks. No native law covers `:375`.

## Wave 4: patch 1 as it is. Next round: `1b-every-plain-refusal-settles.patch`

Base: live + wave4 + merge/1. Applies without fuzz. **Not compiled or run.** 1b replaces merge/1's name list and keeps its limit and notices.

### Why the list of names existed
`advance_manifest_step` was written for a refused action address and for `document.loading` met by a dispatch already under way (a load or import that began after the first pass must refuse the input, not fail the turn and the load with it). No code or test I found relies on another refusal failing the turn (inference). Picker custody, selection demand, commit witness and inactive mode are `ValueError`s, not faults; media, load and config commands do not pass this function. A refusal becomes an app fault frame replying to the same `seq`, and the command retires like a result (read, not run).

### What a refused dispatch leaves behind (condition 1)
Read in source: `finish_refusal` and the receiving's `close_step` retire **only the receiving** (wire, metadata, projection, surface refresh, parsed arguments). They do not touch the app.

| Staged by the dispatch | After a refusal |
|---|---|
| action ingress source slot | marked terminal by `return_source` on every exit; 16 fixed slots, reclaimed. Nothing to do |
| typed command source (producer, command, admission, metadata, caller loan) | **not retired by anyone**. The next action would find `production_pending()` and fail with `typed producer changed its original action storage or factory`, so settling alone would only move the death to the next command. 1b retires it with `close_step` before the input is finished |
| reserved operation, receipt | mounted: not settled, fatal as before |
| typing, emission, scrub, host-event delivery | not provably retired: not settled, fatal as before |

The same read suggests today's `document.loading` settlement can leave the typed source behind when it is raised after the command was produced (`dispatch_typed_command_inner`). Not reproduced. 1b retires it too.

Mechanism: `PluginApp::refused_dispatch_settleable` (default `false`) and `retire_refused_dispatch`; the receiving holds the refusal (`hold_refusal`, `refusing`) and finishes only when retirement returns `true` (`release_refusal`).

### `command.too-large` (condition 2)
The producer's ENCODE step now measures the encoding before `built(..)` debits anything and raises the declared fault `command.too-large` (en/de notice in the Rust table, the TypeScript twin and the fixture). It first checks that the turn could fund the step, so an unfunded turn does not encode. "Spends nothing" means the turn ledger; the encoding itself allocates and is dropped. Maximum: 65,536 bytes.

### Laws
- `original_manifest_plain_refusals_leave_the_next_command_working`: hold, release, settle and close for three codes; a `ValueError` still fails.
- `a_refusal_at_each_dispatch_phase_leaves_the_next_action_working`: a refusal before the command exists (unknown action) and after it was born (`command.too-large`, 70,000-character argument), each retired, then a valid action applies.
- **Not covered:** a refusal after admission but before mounting (`document.loading`, revision mismatch), one during a pending typing or emission, and Save after a refusal (only the browser sweeps do that).

### Still fatal after 1b
In each case the input fails, the actor is terminal, later inputs fail with `actor-poll.terminal`, until Note's recovery reopens the editor.

| Case | Can it become a plain refusal |
|---|---|
| `operation output payload extent exhausted` (`🏪️store/🧵️operation-wire/📦️output/🦀️.rs:50`) | only by raising a fault before the first fragment is written; usually raised after the operation is mounted, where 1b does not settle. Whether it reaches the turn or becomes a job fault I did not check |
| work and grant limits (`consume_retained`, e.g. `retained clone byte progress overflow`) | no: debited effects |
| any refusal after the operation is reserved, or while typing, emission, scrub or host delivery is pending | only with a retirement for that owner |
| `ValueError` refusals in the manifest (picker, selection, witness, mode, foreign owner, absent metadata, busy registry) | yes, one by one; all but the inactive mode need a host or manifest error |
| transport and decode failures of pages, wire, view state | no (`TerminalFault` there already answers as a fault) |
| faults of non-manifest commands (media, load, config) | per arm, not audited |

## Version 2: `1b-v2-every-plain-refusal-settles.patch` (use this; v1 is superseded)

Same base (live + wave4 + merge/1), applies without fuzz, **not compiled or run**.

- `document.loading` after the first pass and a refused address settle whether or not the dispatch is settleable. Before the first pass every plain refusal settles at once (nothing is staged in the app yet).
- After the first pass the typed command is retired **before** the input is answered, so before the next action. That also clears its operation reservation, and closes the leak described above (read, not reproduced).
- It is not retired when it is not this dispatch's: during a host-event delivery, for a host-event command, or once handed off. There the refusal settles at once, as today.
- `RUNTIME_COMMAND_WIRE_MAXIMUM` stays 65,536.

### Is `original_typing.pending()` true during ordinary fast typing?
**No** (read in source). It is `binding.is_some()` of the per-input pass `advance_original_typing_before`, which settles open typing transactions before the addressed action and resets itself when it finishes. It spans the turns of one input, not the time between keystrokes; the open transaction lives in `tool_machines.typing`, which is not a condition. So a text field being typed in does not keep new refusals fatal. Only a refusal raised while that one pass, an emission, a scrub dispatch or a host-event delivery is under way stays fatal (other than the two codes above).

### Could "settle now, retire before the next action" cover all refusals?
Not with the typed-command retirement alone. The remaining cases leave a typing pass, an emission or a scrub dispatch behind, and each would need its own retirement. Typing and emission have close steps; I did not check the scrub dispatch, or what closing any of them does to an open transaction. Plausible, not verified, not in this patch. `ValueError` and budget refusals are not plain refusals and would stay fatal either way.

### Laws (not run)
- Receiving: the two codes settle with `settleable == false` (stands for "typing is pending"); another code does not; before the first pass everything settles; the next input behaves the same.
- App: refusal before the command exists, after it is built (`command.too-large`), and after admission but before mounting (foreign instance id), then a valid action applies and `document_pack` (Save) succeeds.
- Missing: `document.loading` raised by a real app with a load and typing under way.
