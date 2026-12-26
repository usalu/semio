# Second plugin build: what goes in

`$T` is this ticket folder. Every script takes `--root <tree>` and `--check`. Order as listed. Nothing here is compiled unless the state says so.

| # | Change | Owner | Script | State | Laws |
|---|---|---|---|---|---|
| 1 | history decoder stepped in batches | store | `decode-batch/apply.py` | in clone `store-combined`, checks requested (10-13) | four laws in `decode-batch/law.rs` |
| 2 | runtime: retained ledger | runtime | `runtime-ledger/apply.py` | in `store-combined` | see `report-runtime.md` |
| 3 | runtime: batch | runtime | `runtime-batch/apply.py` | in `store-combined` | see `report-runtime.md` |
| 4 | `combineBoolean`: unknown id first, NOT_FOUND naming it | gateway | `combine-ids/apply.py` | live and clone `second-src`, `--check` green; not compiled | live harness `unknown-id` |
| 5 | `setCamera` declares `camera` | gateway | `camera-args/apply.py` (after it: `args-declare/apply.py` for the shared table) | all 14 editors declared in `second-src` (block3d as position/target/zoom, the fields its handler reads); parse-checked; in `check-later/05b` only for the crates listed there | `args-law/check.py` has its own setCamera rule |
| 6 | every required field of an agent-visible action is declared | gateway | `args-declare/apply.py`, then `camera-args/apply.py` | `second-src`: law 229 -> 0 ; not applied to live; compile `check-later/05b-*` (all changed crates, 1 to 3) | `args-law/check.py`, `exemptions.json` |
| 7 | file-picking actions take the content: gateway route | gateway | `file-argument/apply.py` (gateway + `ActionArgDef::file_pick`; live and `second-src`; `gateway-src` only after its law is green), then `pickers/apply.py` (6 manifests, `second-src` only). Order: file-argument before pickers | law requested `check-later/05c-file-argument-law`; `args-law/pickers.py` 0 open in `second-src` (it sees command modules that build `RequestFileOpen`, not pickers built elsewhere: stdio, norm, bounded commands). Byte limits of space, remodeling, generation3d and draw image are 16 MiB or the source limit, to be confirmed per editor. `pickers.py` is not yet part of the repository test | `file_argument`, `args-law/pickers.py` |

Host only, not part of the plugin build: `shared-faults/apply.py` (gateway, in `gateway-shared-faults`), `gateway-test-fix/apply.py`, `interp/apply.py` (checks 30/31), the profile `trial` rows.
| 6b | the law as a repository test (bun): `🛂️manifest/🧮️arg-schema/🧪️tests/⚖️declared-arguments/` | gateway | `args-law/install.py` (with 6, never before) | runs green on `second-src` in 23 s | itself |

## 7: how
A command that declares the file drop port (`fileDrop`, `fileDropBytes`, `fileDropText`) gets an optional `file` {name, mediaType, content} in its published schema; the gateway hands it to the command as `payload` and `name`, as the shell does; without `file` and `payload` it answers PRECONDITION_FAILED naming `file`. The action that opens the dialog is a different command; it keeps the dialog.

## Cold load of long histories (store, state 2026-12-24 03:12)

- Release blocker: 1 / 7 / 32 edits = 8,161 / 51,184 / 323,767 load units; 32 edits do not open in 1800 s.
- Design B (load independent of the history length) will not be ready by 06:00. Written, never compiled: head v2 (`head-v2/apply.py`) and the history window (`sparse-window/apply.py`), both in clone `store-b`. Missing: guest hydration from window + head (revision-chain seeding), fetch request, gateway wiring, background damage check.
- Into this build: row 1 (decode batch), which changes turns per unit, not units. Plus, if found in time, the removal of the more-than-linear part of the decode.
- Law in work: `load_units_stay_linear_in_the_history_length` (spr history tests, clone `store-combined`: `📡️spr/📜️history/🧪️tests/🔬️unit/⚖️load-units/`), units per decoder phase for 1/7/32/100/300 edits. Run log `🗑️generated/editors/store-units.log`.
- Store B progress (clone `store-b`, never compiled): `chain-seed/apply.py` (after `head-v2`): a revision chain that starts partway, carried by every accumulator builder, law in the ledger crate (`semio-os-store-ledger`).

## The assembled source (2026-12-24, 03:37)

`sh $T/final-source.sh` builds `.cache/native-mcp/final-src` from zero: `gateway-src`, then the steps below, each checked before and after (`--keep` reruns the steps without cloning). Proven from zero once, exit 0; log `🗑️generated/runtime/final-source.log`. **Nothing in the clone is compiled yet.**

| Step | Change | Applied | Law result |
| --- | --- | --- | --- |
| 1 decode-batch | history decoder stepped in batches | yes | pending (`check-later/02`, `03`) |
| 2 runtime-ledger | ledger accounting on the fields | yes | green: `01-ledger-law`, 29 passed |
| 3 runtime-batch | maintenance units per session turn | yes | pending (`04`) |
| 4 combine-ids | `combineBoolean` names the unknown id | yes | not run (live harness `unknown-id`) |
| 5 args-declare | shared declarations | yes | `args-law/check.py`: 0 missing |
| 6 camera-args | `setCamera` declares its camera; extended by note, writer, draw, remodeling | yes | same |
| 7 args-declare-more | 62 declarations that `second-src` held and no script wrote (the check reads generated descriptors, which are older here) | yes | same |
| 8 args-law | the law as a repository test | yes | not run here |
| 9 file-argument | gateway `file` argument | yes | pending (`05c`) |
| 10 pickers | the six pickers name their import | yes | `args-law/pickers.py`: 0 open |
| 11 draw-vector-export | headless vector export prepares its scene | yes | not run |
| 12 media-refusal | MediaOut lends the recipient | yes | not run |
| 13 small-error | 40-byte receiving refusal from `perf-src` (without its host poll loop) | yes | not run; a worker check of `perf-src` was green |
| 14 codec-burst | codec operations in bursts | yes | pending (`00b`) |
| 15 load-fix | store agent's load fix (`load-fix/apply.py --root`) | **missing** | - |

Left out: the guest input loop (law red).

The same steps apply to the live tree, except step 7: nine of its declarations have no matching anchor there (generation2d 6, sequence `setStepParams`, remodeling `importVideoBytesPayload`, raster `applyFilter`); live's manifests have changed and they must be reconciled in the final merge.

Compile check: `check-later/20-final-check-1..4.json` (52 component packages, `🌎️hub/Cargo.toml`, 13 each, target `wasm32-wasip2`). The target needs the one line I added to `night-checks.py`; a runner started before that checks natively and misses wasm-only code. Each part has the runner's 40-minute limit.
- 03:40 native decoder on real saved pairs: 286 / 1,255 / 5,685 / 20,895 units at 1/7/32/100 edits; live 8,161 (1) and 323,767 (32). The decoder is not the source of the live units.
- `load-trace/apply.py` (`--root`, `--check`, `--remove`) is in `final-src` for the trace note build (`[load-units]` lines). Cold opens afterwards: `sh store-cold.sh <gateway>` with cuts in `🗑️generated/store-cuts`.
- `fewer-units/apply.py`: identity validation per grant and a sorted index for the duplicate check (phase 8, logarithmic); in clone `store-units` with the unit law (bound per edit up to 3000), compile queued, not in final-src.
- 04:32 cold opens, traced note from `final-src`, gateway-set2-succession: 1 edit 34.8 s, 8,567 units, 131 polls; 7 edits 243 s, 59,545 units, 1,040 polls; 32 not run to the end. Batching did not change units. Phase lines are lost: the gateway drops guest stderr. `load-trace/forward.py` (host, in `final-src`) forwards `[load-units]`; a gateway build from `final-src` is needed, then `CUTS=1 sh store-cold.sh <gateway>`.
- Laws: `decode-batch` damaged-record law ok, the cancellation law itself was wrong and is corrected; the fix `decode-batch/fix-work-demand.py` is in `final-source.sh`.
- `load-fix/apply.py` does not exist yet (the source of the units is not known).
- 05:08 verdict (store): design B, not a direct correction. Measured: decoder 286 units per 1-edit pair (of 8,567 live); the status counter mixes decode items, hydration steps and replacement records, so the old "DecodeParent 98 %" was wrong. Live per-phase split NOT obtained (forwarder gateway silent: the host's archive-trace switch has no caller; fixed in `final-src` by `load-trace/forward.py`, needs another gateway build). Native per-phase law stops at 1 edit ("receiving decoder absent" in DecodeForward, a harness/payload fault to fix).
- B: written in `store-b`, never compiled: `head-v2`, `chain-seed` (revision chain from partway), `sparse-window`. Missing: hydration and store replacement from window + head, fetch request, gateway wiring, background damage check.

## Design B, revised: a load hydrates 0 edits (store, 05:15)

**Load.** The host gives the guest the genesis pack and a *load window* of the log: header, dictionary, composition, conflicts, viewer, and one head; no covered edit and no covered transition. The head state says where the chain stands: `horizon.before` = revision chain digest after the last applied edit, `horizon.omitted` = number of applied edits, `through = 0`. The guest starts the revision accumulator there (`seed_window`) and takes the head snapshot. Edits after the head are the only ones hydrated; with B the head is written after every quiet save (`HISTORY_HEAD_MAXIMUM_LATER_EDITS` 4 -> 0).

**Cost in guest units.** 0-edit load (about 1,600 to 1,900 live) + snapshot decode (grows with the document, one step today) + 0 per covered edit. The damage check is host only. A later edit not yet covered costs about 8,500 each.

**Save.** The guest appends what it authored; the host adds it to the whole log with `history_window_tail`. A windowed guest never saves a whole document.

**On demand.** Undo, redo, revert, checkout, branch, supersede, merge and `history_get` need omitted edits: the guest refuses with `history.windowed`, the gateway loads the whole document once (progress, cancellable, no fixed deadline) and repeats the command. **Limit: that full load still costs about 8,500 units per edit (32 edits about 1,100 s). B fixes open, edit and save; the history verbs stay broken for long histories until the per-edit defect is found.** Fetching single edits (`history_window_edits`) comes after.

**Invariants.** (1) revision of a windowed store = revision of the whole store, after load, apply and group commit; (2) state = head snapshot + later edits; (3) window + authored edits appended to the log = the same save as from a whole store; (4) no path of a windowed guest may drop or rewrite omitted history; (5) without a current head the load is whole, as today.

**0-edit load (15 s, 0.91e9 guest instructions).** Not measured by me. The performance profile says: live cleanup pump about 51 % (job session step 44 %), input event decoding about 24 %, ladder and hydration at most 12 %. So it is per-unit overhead of the runtime, not the store's work; it needs its own correction on that side.

**Owners.** Jobs agent `ad681004b258c5f56`: compile `store-b`, then `📇️head`, ledger, engine, initialization, hydration, plugin ladder. Store: `📡️spr/📜️history/🪟️window`, the host's load window (`🏪️store/🚪️io/📝️text/🪟️load-window`, new), the MCP gateway.
- Window rule agreed with jobs (05:10): the host gives a window only when the head's history has no exception, no reordered or undone edit and no redo (else the whole load). A windowed store does write heads (`history_head_state_at`: edits = own + omitted; transitions are the host's to know); `history_head_seal` stays none for it. Refusal code `history.windowed`.
- Window rule, AS BUILT so far (06:35; do not rely on more): a window is handed out only for a history with NO undone, reordered or redoable edit (else the whole load). Next step: undone ids allowed. A pending redo and a reordered edit keep loading whole, acceptable only if the digest correction makes a full load of 32 edits cheap in the coming measurement; otherwise both go into the window rule too.
- 06:35 `head-alternative-fix.py` (live and `store-b`): opening by head validated the history before the head's alternatives were in the envelope, so a document viewed on an alternative failed to open ("unknown active alternative"). This bug is in the gateway/store parse path of set 2 as well.
- Undone ids in the window, next step (not written): window head `through` = log records omitted, `except` = dead ids, `redo`/`then` still empty (a pending redo or a reordered edit still loads whole); the windowed store keeps (log omitted, except) for the head it writes and for `history_head_state_at`; redo ids without content later.
- 06:55 window cases (coordinator: all three must open by window): one change — the windowed store keeps the loaded head position and writes it back with `then` += its own new applied edits (the host re-normalises at each load from the whole log); head writer and `history_head_state_at` must count log records, not applied edits; pending redo additionally needs the redo chain digest in head and accumulator. Estimate: undone + reordered ~10:30, pending redo ~12:00, given one compile per ~30 min. Guest `history_get` refusal: proposed to the editors agent.
- 07:40 `window-position/apply.py` (after load-window; clone `store-b3`, compile queued): a windowed store keeps the head position it was loaded with and writes it back extended; histories with undone or reordered edits open by window (at most 4,096 named ids), a pending redo still loads whole.
