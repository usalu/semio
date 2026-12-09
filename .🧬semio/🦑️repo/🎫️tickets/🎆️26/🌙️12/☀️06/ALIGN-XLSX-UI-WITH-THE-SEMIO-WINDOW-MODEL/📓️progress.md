# 📓️ XLSX Window Model Progress

## Status (2026-12-09)

| Step | State |
| --- | --- |
| Audit and design | Done: [📐️design.md](📐️design.md), [xlsx-ui-inventory.md](xlsx-ui-inventory.md), [framework-scope-api.md](framework-scope-api.md) |
| XLSX refactor (tools, commands, navigator, Details and Source split, pin option) | Done and tested (Base 24, `editor_laws` 45, Strict 29, Transitional 43) |
| Framework: tool shortcuts, engagement refresh, compile fixes | Done and tested |
| Navigator row layout and compact tree controls | Done, verified live (label 49 px, input 78 px, icon-only remove 22 px) |
| Browser journey (en, de) with openpyxl oracle | **All 8 steps pass in en and de on the final 17:24 office build** (with the audit fixes): boot, V and A tools, array formula and recalculation, edits shared by two grids, worksheet pin, navigator lifecycle, Source window, openpyxl save (`Data, Sheet3, Sheet2` / `Data, Tabelle3, Tabelle2` checkpoint, `B2:B4 =A2:A4*2`), no faults. Live check: the Document palette now lists only the four worksheet commands (raw-XML commands hidden) |
| Shared draft defects (found live) | Fixed in TS with React laws and a shared fixture: views of one draft target overwrote each other's render callback (pinned grid edit lost), and a replaced node released the draft its successor still used (rename on blur lost) ([pinned-grid-edit.md](pinned-grid-edit.md)) |
| Framework fixes found by chasing that stall | Five fixed natively with laws (below); all confirmed live on the final office build |
| Pane rebuild with the named receiving gates and the `no-plan` clamp | Built 13:09 on the fourth attempt (three disk-guard aborts). The stall persists, and only the wrapper gate `receiving:adaptive-not-admitted` fires; a Sonnet agent is tracing why ([receiving-gate-mystery.md](receiving-gate-mystery.md)) |
| Arena tests | Green: test-side fixture close and row headroom ([hub-descriptors-and-catalog.md](hub-descriptors-and-catalog.md)) |
| Design audit | 29 items, 12 findings ([xlsx-philosophy-audit.md](xlsx-philosophy-audit.md)). In scope and fixed: raw-XML commands hidden from the palette (V7), inline name inputs for Details add (G3). V1 kept: a window option can only write its config through an action. V2 to V6 fixed in the framework: `AppDefinition.scopes` (ambient tools, interaction owners, panel slots) with `scope_violations`, a 15-case language-agnostic fixture, Rust and TS tests, and XLSX scope laws ([taxonomy-v2-v6.md](taxonomy-v2-v6.md)) |
| Rules audit | Two locale fallbacks in the grid fixed (exhaustive `match` over En and De). Remaining findings listed in [rules-audit.md](rules-audit.md) |
| Hub descriptors | All 11 stdio hub pairs fresh (`descriptor_is_fresh`). semio and image fit the warden cap through the `appLibraries` carve (per-app-library crates), not by raising the cap ([semio-image-carve.md](semio-image-carve.md)) |
| Hub editor catalog | Warden cap killed the single crate (rustc plus ld 9.8 GB). Carved into generated per-owner law crates of at most 10 editors, each assembling only its own package; snapshot edits checked and dispatched as app commands. XLSX 6 of 6 pass. Catalog-wide results and remaining non-XLSX defects in [editor-catalog.md](editor-catalog.md) and [status-2026-12-09.md](status-2026-12-09.md) |
| Cleanup | Pending |
| Ticket | Open |

## Framework Defects Found Through the Stall (2026-12-08)

1. **Intent route latency:** a pressed window control took 873 to 900 turns against 12 to 27 from the palette. `advance_intents` now repeats quiet progressing steps within the slice ([intent-route-latency.md](intent-route-latency.md)).
2. **Worker-stage admission starvation:** command ingress took the turn's single payload-page grant first, so the waiting operation was refused every turn. `TurnReserve` now holds that grant for the continuation ([worker-admission-starvation.md](worker-admission-starvation.md)). Live, the press now leaves the Worker stage.
3. **Command-ingress livelock:** the parsers reserved a 1.5 MiB value stack, but a turn releases only 1 MiB, so the close step was never fundable; an alias loop also spun. Parse limits now fit the release share, and the reserve holds release bytes ([command-ingress-livelock.md](command-ingress-livelock.md)).
4. **Receiving quote never fundable:** with the receiving scope held, the quote equals the whole grant plus setup and control rows, so the plan was always `None` (`receiving:no-plan`). Soft quotes now shrink to what can be funded ([receiving-admission-exit.md](receiving-admission-exit.md)). Every silent exit now has its own gate name.
5. **Refusal detail:** the input ledger kept only the fault code. `faultRefusalDetailV1` now keeps the message, which says what the operation waited on.
6. **Stale tests:** a job-context law encoded behaviour that changed on 2026-11-28 ([job-context-close-denials.md](job-context-close-denials.md)), and the mounted-owner tests need three env vars, which their script now checks up front ([mounted-owner-authority.md](mounted-owner-authority.md)).

## Incidents

- **Harness import broken by a concurrent move (17:28):** another agent is moving `🏃️process/📦️artifacts` into `🏃️process/📦️packages/🟦️typescript/📦️artifacts`; about ten imports already point to the new place before the files moved, so every bun script importing repo tooling fails. The journey harness now imports `repoPlaywrightBrowsersPath` from the repo environment module directly and no longer depends on that chain.
- **Open follow-up (framework):** other strict reserved verbs (copy, cut, paste, import-media, interaction verbs) can still end in an unattributed stale refusal when they overlap a document commit; fixing it needs the operation id on the fault ([note-shell-command-completion.md](note-shell-command-completion.md)).

- **Stale XLSX component in every pane since 04:17 (found 14:17):** XLSX runs in the `stdio-office` component (`spawn.stdio-office.s.stdio.xlsx…`), but the boot script rebuilt only `stdio` and built `office` only when missing. Every framework fix after 04:17 (intent latency, turn reserve, release share, quote clamp, gate names) therefore never reached the browser, which is why no inner gate name ever appeared live. The boot script now rebuilds both by default (`SKIP_STDIO` and `SKIP_OFFICE` opt out); the office component is rebuilding.

- **Worktree wipe at 08:06:** about 74,000 tracked files, including all of `✏️s/🔌️plugins/🗄️stdio` and the root `Cargo.toml`, vanished from the shared worktree. The replica restored them by 09:07. Every XLSX and framework edit survived. Builds paused for about an hour.
- **Disk:** free disk keeps falling to 11 to 13 GiB, because host test targets grow to 22 GiB and the repo's sparse images (`fixed.dmg`, `~/.lv.asif`) grow too. The guard aborted the pane build twice. Deleting the 22 GiB host target was refused by a safety check, because it was my working directory, and is left to the dev.

## What changed for the user

- **Tools (app-wide):** the edit mode has `selectCells` (V) and `arrayFormula` (A). The shortcuts work in both the React and the WGPU shell. Activating a tool refreshes every window's engagement.
- **Commands (app-wide):** `set-cell`, `set-array-formula` and `create-array-formula` moved from the grid window to app commands. The grid keeps only the gesture: the array-formula input appears only while the `arrayFormula` tool is active, and its range comes from the cell selection rather than typed text.
- **Navigator (one purpose, worksheet list):** rename, move up and down, add and remove all act on the item, with no typed sheet names. `rename-worksheet` takes `value`.
- **Window option:** the displayed worksheet is a per-grid option (`set-worksheet-pin`) on editors and viewers. A law checks it for every build.
- **One purpose per window:** the Details window was split into a Details tree and a Source window (with Apply and Discard). The two are shown as tabs, across 83 editors.

## Verification so far

- **XLSX libraries:** Base 24, Strict 29, Transitional 43.
- **XLSX laws:** `editor_laws` 40, `clipboard_laws` 25, `edit_rules_laws` 13.
- **Pin and contract:** pin library 6, contract 39, `details_node_budget` 2.
- **Shortcuts:** React suites 39; native shell-docs 2, builder 2, wgpu `app_tool` 2.
- **Pump crate:** 10.
- **Save round trip:** openpyxl finds the saved workbook equal to the imported one.
- **Hub:** `check` of the stdio, office and pdf components exits 0.

## Problems Faced and Fixed

1. Strict and Transitional referenced a removed `clipboard::window_definition`. They now register the grid as Base does.
2. **Framework turn starvation:** a pending `MediaIn` page spent about 54 of the 64 interactive items each turn, so the open continuation never got a funded step and opening a workbook never completed. Fix: reserve one receiving step before command ingress and release it before the continuation. A new law covers it.
3. **Harness save bug:** the harness ignored `LoadOperationDocument` and stopped before the import settled, so the save wrote an empty workbook.
4. **Pin law:** it wrongly expected no grid option on viewers.
5. **Compile breaks:** a missing import in the WGPU pointer crate (E0425), and recursion overflow in frame-presentation (E0275, fixed with `recursion_limit`).
6. **Worksheet pin:** `ViewerPinCommand` missed `TOOL_JOB_IDS`, which made the office component panic on startup.
7. **PNG editor:** `set-pixel-region` was declared both as a window action and as an app command.
8. **Text component:** its descriptor test lacked dev-dependencies.
9. **Arena test:** an initializer was missing the new `mounted_policy` field.
10. **Disk:** it ran out repeatedly, falling to 13 GiB. Causes were incremental output of 24 GiB, duplicate targets, stale lanes and wasm intermediates. Fix: `CARGO_INCREMENTAL=0` everywhere, one shared target, deleting stale November lanes and caches.
11. **Paths over 256 characters:** the ticket-local target produced them. Fix: the target moved to `.cache/b/tmp/xlsx-align`.
12. **Tooling:** the `repo` CLI fails and running in the Terminal panel was refused. Fallback: native Cargo wrappers behind `resource-guard.sh`.

## Found by the Browser Journey

1. **Navigator could not select a sheet:** the tree row grid gave the control column `max-content`, so the sheet label collapsed to 0 px. The value column is now capped at 60% (`🌳️Tree/🎨️chrome/🟦️.tsx:24`) and the label keeps at least 40%.
2. **Add worksheet hangs from the navigator button only:** the same command through the palette completes. After the receipt unit the operation makes zero-item units until the stall ceiling faults it. A native harness (`🔬️shell-commands`) drives both routes; natively both settle, but the button route takes about 30 times more turns. The live cause needs the store probes in the rebuilt wasm.
5. **Compact navigator controls:** one shared rule and fixture in React and WGPU collapse row buttons to icons when inputs would drop below 48 px.
3. **Journey corrections:** the anchor cell of an array formula edits the formula (`=A2:A4*2`) by design, and the computed values show in the other cells and in Details. Tool state is read after reopening the tool panel. Edits use cells visible in narrow split grids, because the grid scrolls with its own windowing.
4. **Debug noise:** another agent's `[stallprobe]` probes log about 600 console errors per run. The journey ignores only those lines.

## Open and Anticipated (12:35)

- **Next:** free disk, then rebuild the pane (about 50 minutes) with the `no-plan` fix. Then one press shows either a settled add or the exact refusing gate. If a further defect appears, expect one more fix and build cycle (about 1 hour).
- **After the stall:** journey steps 4 to 7 in en and de: worksheet pin, rename, move, remove, Source window Apply and Discard, and the openpyxl oracle. These paths were never reached live, so expect one or two more UI defects.
- **ETA:** about 2 to 4 hours after disk is freed, dominated by wasm builds (each 45 to 55 minutes).
- **Risk:** the shared worktree can be rewritten under running builds (the 08:06 wipe); restored files keep old mtimes, so Cargo may not rebuild them.

## Resource Use (12:35)

- **Running:** one Sonnet agent (descriptors, catalog, arena; paused on builds), and the pane build waiting in the guard.
- **Finished today:** seven Sonnet agents (stall analysis, intent latency, Worker starvation, ingress livelock, receiving exit, mounted-owner, job-context).
- **Limit:** disk, not CPU or memory. Load is about 5 with 70% memory free. Two heavy Cargo jobs fill the disk within an hour, so more parallel agents would only abort each other's builds.

## Development-Speed Improvements

1. **A wasm-free reproduction of the live pump:** each live stall today needed a 50-minute wasm build per probe, and the native harness never matched live. A host shell harness that runs the real shard turn loop with the browser's grant, fuel, clock and deadline settings, and the same press and palette wires, would turn a 1-hour cycle into seconds.
2. **Named silent gates everywhere by default:** every `Ok(false)` or zero-progress exit in the reactor and job crates records a named gate, and the stall fault shows that name in the toast tooltip and in the ledger line. Today the cause of a stall took five builds to see.
3. **Stall fault messages across the guest boundary:** the fault message ("waiting on ...") was lost between the program and the shell, and only the code arrived. A contract law should pin that the message crosses intact.
4. **Disk budget as a first-class resource:** one shared target per machine with LRU eviction, test executables deleted after each run, and a disk reservation for the critical-path build so other agents cannot abort it. The repo's sparse images should report their growth.
5. **Rebuild on content, not mtime:** the replica restores files with old mtimes, so Cargo can silently keep stale crates. Content-hash fingerprints (or touching restored files) avoid testing stale wasm.
6. **Incremental wasm components:** split the 240 MB stdio component, or build one app per component for development, so an XLSX change rebuilds in minutes instead of 50.
7. **No interactive prompts for agents:** a tool an agent is not allowed to use should fail at once, not wait on a prompt; one agent lost 7.5 hours that way.
8. **Scope laws in `semio_plugin`:** reject window actions that mutate the artifact, ids declared both as window action and app command, modes with picking but no tools, and window bodies with more than one root kit.
9. **Fast per-crate checks on save and descriptor freshness inside the normal test,** as listed before.
