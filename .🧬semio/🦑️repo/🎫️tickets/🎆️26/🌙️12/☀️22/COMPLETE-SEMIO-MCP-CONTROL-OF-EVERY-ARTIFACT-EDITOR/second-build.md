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
- 11:25 `history-facts/apply.py` (after window-position; `store-b3`): `history_facts()`, `history_omitted()`, window head carries omitted transitions; law queued with window-position in batch-3.

## Conditions for the plugin build (24 December 13:18)

1. The source is **live-next**, frozen for the whole build (first line of `report-live-tree.md`).
2. **Publish the full catalog from this source.** The generated catalog in live-next and in the live tree lists note only (a local-test build), and `sets/2/catalog` belongs to the frozen line. Roster: 49 plugins + the extension `playbook-module-procedural` = 50 packages, 100 kinds; checked against live-next, none new and none missing.
3. The gateway for the final live test must be built or started with that catalog. `live-final.py` refuses a catalog that lacks a plugin of the roster.
4. Hand over the models folder (argument 3 of `live-final.py`), layout `<plugin>[-lean]/location.local-test.json`.
5. The landing takes over the full catalog, never the one with note only.
6. **Descriptors must be produced again for every plugin** (13:26): the registry step silently drops each plugin whose committed descriptor is on another app channel; in live-next 69 descriptors are on channel 25, the host on 27. That is why the catalog lists note only. So per plugin on the worker: component, then its descriptor on the host's channel, then both back here; `catalog-final.py` gathers them and refuses a foreign channel by name.
- 13:40 fixed in `history-facts/apply.py` and `store-b3`: the tuple replace had also changed `HistoryHeadState::follow`’s signature.

## Catalog step (editors agent, 24 December ~13:45)

**What makes the catalog.** `📇️registry` `generate` (render over the publication `✏️s/🧑‍💻dev/🧩️catalog/🤖️generated/📣️publication.json`): inputs are the tree's Cargo manifests and the **committed descriptor pairs** (`🔣️.json` + `🛂️.descriptor.semio`), no component bytes. The pairs come out of built components (`semio-plugin-describe`), one plugin at a time, so they can come from any number of workers: two small files per plugin.

**Why it lists note only.** Not overwritten by a local-test build: the render leaves out every plugin whose committed descriptor speaks another app channel (`live-next`: 69 on 25, 3 on 26, 5 on 27; host 27). No local-test script writes the catalog, so none needed a change.

**The step.**
1. Per plugin on a worker: `<bun> plugin-step.mjs <tree> <plugin> <out>` → `<out>/<plugin>/{📦️component.wasm, 🔣️.json, 🛂️.descriptor.semio, hashes.json}`; refuses a descriptor that is not on the tree's channel. **Not run yet** (asked the fleet session to run it for note).
2. Here: `<bun> catalog-final.ts <tree> <collected> <catalog out>` — the registry's own render reads the collected pairs in place of the committed ones; no copy, the tree is not written. Refuses, naming each: other channel (with number), changed file, two pairs, a roster plugin without one, anything the render leaves out, not 50 packages / 100 kinds. Needs memory: run under `repo capacity run --memory=2048` (unleased it is terminated).
3. The landing takes the collected pairs into their owner folders and this catalog.

**Product correction in `live-next`.** `generate --complete` refuses an incomplete catalog, naming every plugin left out and why (`requireCompleteCatalogV1`, law `📇️registry/🧪️tests/📇️complete-catalog`, 3 cases pass); `complete-catalog/apply.py`.

**Set 2.** Its components are not all here: only draw, norm-eurocode, note, stdio-bim, stdio-media have a built component and pair on this Mac.

## Plugin build, runnable order (24 December ~14:00)

`T` = this ticket, `<bun>` = the tree's bun. `<out>` = `.cache/native-mcp/plugin-build/<source>` on this Mac.

1. **Freeze live-next** (live-tree session; first line of `report-live-tree.md`). Nothing is written into it from here on.
2. `python3 T/live-next-locks.py <live-next> --write`, then `python3 T/live-next-edges.py <live-next> --write` for the locks the first cannot resolve. Every later step runs `--locked`.
3. **Component, on a worker** (the fleet runs one cargo command per request, returns the file with its sha256, starts no script and returns no native binary): per plugin `--action=build --configuration=prototype --target=wasm32-wasip2` of its component package (the fleet applies the profile under the name `dev`, so the hash is its own and is compared only with the returned file). Requests are grouped as `fleet-groups.json` (group 0: 32 plugins, group 1: 16, then `sourcing` and `playbook-module-procedural`, own workspaces). No measured minutes exist. **Trial: draw or cad** (note's link peaks at 5.4 GB).
4. **Emitter, here, once:** `semio-plugin-describe` of the same frozen source through `native-cargo.sh` into `.cache/native-mcp/models/t-next`. The emitter of the frozen line (`models/t/prototype`) does describe on channel 27, but its WIT is older (`📜️events.wit` differs: `natural-source-action`), so it is not used.
5. **Per plugin, here, one at a time:** `<bun> T/plugin-step.mjs <live-next> <plugin> <out> <component.wasm> <emitter>` → descriptor pair on channel 27, actor image, pair check, `hashes.json` with the measured memory peak. A folder is complete only with `hashes.json`.
6. `repo capacity run --memory=2048 --cpu=1 -- <bun> T/catalog-final.ts <live-next> <out> <out>/catalog` (first trial with `--partial`). Checks hashes, channel, 50 packages, 100 kinds; writes each plugin's `location.local-test.json`.
7. **Gateway** from the same frozen source. It reads the catalog at run time (`SEMIO_PLUGIN_CATALOG`), so a corrected catalog needs no new gateway.
8. `python3 T/live-final.py <gateway> <out>/catalog <out>` (detached); it needs the full catalog and takes each plugin as soon as `<out>/<plugin>/location.local-test.json` exists (written by step 6).

**When one plugin fails, nothing else repeats:**

| Fails at | Restart |
|---|---|
| step 2 | locks only |
| step 3, one plugin | that request, after the source correction; the other components stay valid if the correction touches only that plugin's crates |
| step 3, a shared crate | correct it; repeat only the plugins without a returned component. Returned ones stay if the change cannot alter their wasm (host-only, test-only); decide per change |
| step 4 | the emitter build only |
| step 5, one plugin | that call only (component stays) |
| step 6 | correct the named plugin, repeat its step 3 and 5, render again |
| gateway | step 7 only |
| step 8 | start it again: finished checks are kept; delete `.cache/native-mcp/safety/live-results/final/<kind>.json` to repeat one kind |

**Not verified yet:** `plugin-step.mjs` has never run; the gateway has not loaded a location manifest whose `root` is a collected folder. Both are settled by the trial.

## Emitter build here in small requests (24 December 17:0x)

`sh emitter-build.sh <tree> <request MB> <compiler limit MB> [heavy crate …]` (`rustc-gate.py` ends any compile above the limit and lists it in `🗑️generated/catalog/rustc-peaks.txt`; `--keep-going` builds the rest). Request 512 MB, limit 380 MB, one job: admitted within minutes. **Build folder `models/b-next`, its own for live-next:** Cargo's unit names do not depend on the tree, so `models/b` (built from the frozen line) handed stale units to live-next (a false E0599). Never share a build folder across source lines.
- 16:2x design B order now: … window-law → window-position → history-facts → window-flag (load window head says it is one; `applied()` empty in a window) → projection-retire (ledgers retired before a second projection; a product defect also in live-next: `store_from_pair` of a replayed open and the check-in replay panic for any history with a checkpoint) → window-history-refusal → replay scripts → lock-edges. Dry run on a clone of live-next (`.cache/native-mcp/design-b-dry`): every script up to the replay ones applied without conflict.

**Peaks and what is left (24 December ~17:35, by reading; the ladder was ended at its 1200 MB step, which was never admitted).** Highest finished compiles: replication-command-ingress 782 MB, value-derive 740, ui-contract-components 735, ui-contract-presentation 716, ui-declaration 684. Ended above 750 MB and not built: `semio-framework-kernel`, `semio-framework-manifest-arg-schema`, `semio-os-directory-schema` (their true peaks are unknown, only above 750-830). Of the emitter's 354 path crates 277 are built; the other 74 wait behind these three and have no measurement; the link has none.
**Lowering by configuration:** codegen is already at opt-level 0 / codegen-units 256 / no debug info for manifest-arg-schema and directory-schema (their memory is the front end's; no flag lowers it). Only the kernel is optimised (opt-level 3) by the profile; `emitter-args.mjs` now builds it at 0 (`EMITTER_SLOW`), prepared, not tried. 900 MB granted at once will therefore probably not do for those two: they need about 1,200 MB or a larger machine.

**Rule for this Mac (24 December 17:3x):** descriptor and catalog steps must not run cargo on the `🌎️hub` workspace (resolving it alone takes about 1.5 GB). Measured: `catalog-final.ts --partial` (note collected) 761 MB peak, 57 s, **no cargo call** (checked with a logging `cargo` on the PATH); fifty plugins need one render at the end, not fifty (a render per arriving plugin is optional). `plugin-step.mjs`: measurement below.

## Gate before the fifty (24 December 18:15)

"It compiles" is not enough: at 18:10 live-next compiled, and yet its guest did not answer the state parts `records` and `head` its own gateway asks for on every save (kept from others' newer file at the comparison). So:

1. `lost-features.md` (audit: our work in final-src or gateway-src that live-next lacks) has no open LOST entry.
2. **One plugin first** (draw; the smallest lean one that has edits), built from the frozen live-next, described, with the gateway of the SAME tree, and the whole live run on it: open, edit, save, second edit on the loaded document, undo, redo, check-in with a checkpoint, history list and details, export, import, inference, close, open again, two gateways on one folder.
3. Only when that is green are the other 49 built.
4. gateway-window and every opening by window stay out of this build.

**State 24 December 21:00.** The 1200 MB step waited 3 h 26 min and was never admitted (governor: other programs hold the memory, "can provide 0 MB" above the 3276 MB floor; swap 9.8 GB); ended, turn released. The same held `plugin-step.mjs` at 1536 MB, so its memory is still **unmeasured**. Only requests of at most 512 MB (light lane) are admitted here today. The emitter therefore cannot be built on this Mac as it is loaded: it needs about 1200 MB for three crates (and an unmeasured link and 74 crates behind them), a restart/closing of programs, or another machine that can return a native binary.

## Emitter on this Mac

- The 1,200 MB step (kernel at opt-level 0) was never admitted in 3 h 26 min and was ended; not to be restarted here.
- Built: 277 of 354 path crates. `framework-kernel`, `manifest-arg-schema`, `directory-schema` need more than 750–830 MB per compile; the other 74 crates and the link are **unmeasured**.
- The description step (`plugin-step.mjs`, the emitter run) is **unmeasured** (1,536 MB never granted).
- Catalog render: 761 MB peak, 57 s, no cargo.

## Description step as a fleet request (worked out 24 December, reading only; nothing sent)

**Sizes (note, batch build):** component 294,099,734 B; `🔣️.json` 258,509 B (19.5 KB gzipped); `🛂️.descriptor.semio` 78,158 B (16.6 KB); actor image 22,880,472 B.

**What the regular operation gives** (`repo fleet run … cargo carried`): `--action=check|build|test`, packages, one `--filter`; it returns built components and `cargo.log` by sha256. No binary is run for us and no other file comes back. There is **no request kind that runs a built tool**. Returning native binaries (`--bins`) is `fleet-native-patch.py`, **not published: the user's decision**.

**The one route inside the operation: `--action=test`.** It needs new source that does not exist: a test in `semio-plugin-describe` that describes a component file lying beside it in the uploaded folder and writes the two descriptor files (base64) straight to `std::io::stdout()` (not captured by the test harness), so they arrive in `cargo.log`. It does not touch the held `native` stage (it is an ordinary remote test on a worker that already serves Cargo), but it uses the log as a file channel: that is a judgement the coordinator should make knowingly, not a given.

Proposed, per plugin (after its component build request):

    repo fleet run --on any --platform=darwin-arm64 --memory=4300 --language=en cargo carried \
      --source=<copy of the frozen live-next + the test + the component> --action=test --configuration=prototype \
      --packages=semio-plugin-describe --filter=describe_the_carried_component \
      --output=.cache/f/remote-operations/describe/<plugin> .

- **Input:** the frozen source, the test, and the component inside the folder (`target/` and `.cache` are not carried). Each plugin means a new source digest and an upload of its component (note: 294 MB raw; compressed size not measured), fifty times.
- **Output:** `cargo.log` with about 450 KB of base64 for the two files. The actor image (23 MB) does not fit that route: the models would be loaded without `preparedActor` (the gateway then prepares on first use; cost unmeasured).
- **Memory:** 4,300 MB is what the component requests use and what a 16 GB worker can give. Building the emitter there should fit it (largest compiles seen here: about 0.8–1.2 GB); running the description has **no measurement**.
- **Unproven:** all of it: the test does not exist; whether the log carries 450 KB unshortened; the description's memory and time under the worker's grant; `--locked` for this package; the upload volume.
- **Cheaper alternatives, both the user's:** publish `--bins` (then the emitter comes back once and runs here, if this Mac has about 1–2 GB free, unmeasured), or free memory on this Mac / restart it and build the emitter here in small requests.

- DECISION 03:05: all fifty components are linked LEAN (lto off, by the wave link profile, shared schema untouched): thin LTO in 26 of them was what needed 8,200 MB; release builds link lean by default. Pilot draw, then note.
