# Review 4 of the atomic-gesture stage (kernel, ui, app-channel, wire-contracts, packages, os plugin / renderer / mcp)

2026-12-23. Nothing was compiled (no Cargo, no tsc). All paths are in `Z/atomic-gesture/tree`; nothing was written to the live tree except this file.
`M` = `🧰️framework/🛍️products/💻️os/🔨️modules`, `S` = `M/📺️renderer/🧑‍🎨engine/🧱️elements`, `W` = `S/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging`.

## Fixed

| Where | Wrong | Fix |
|---|---|---|
| `M/🌉️mcp/🏠️workspace/🧪️tests/🔬️quick/🕰️artifact-history/🦀️.rs` | `copy_folder` and `first_array` deleted but still used (compile error); `history_verbs_can_be_walked_back_and_name_their_author` deleted although its fixture section remains | all three restored from base |
| same, `two_authors_conflict_…` | still sent `resolution`, expected `APPROVAL_REQUIRED` | dismisses both records, no approval |
| `M/🌉️mcp/🧬️schema/🧾️scope-exports-and-validation/🦀️.rs` (not staged before) | exported `ConflictResolve*` while the catalog registers `ConflictDismiss*` | renamed |
| `M/🌉️mcp/🧬️schema/🧪️tests/🕰️history-tools/🧫️fixtures/🔣️.json` (not staged before) | four `ConflictResolveInput` cases | `ConflictDismissInput`; `resolution` and `approvalHandle` are now refused |
| `S/🔌️PluginRuntime/🧷️handle-contract/🟦️.ts:196`, `S/🏛️ShellHost/🌉️agent-artifact-route/🟦️.ts:32` | conflict port still typed `resolution: number` (type error against both callers) | `{ conflictId }` |
| `…/🌉️agent-artifact-route/🧪️tests/🟦️.test.ts` | expected `resolution: 1` | updated |
| `S/📌️ChromePanels/🧪️tests/🧩️component/🟦️.tsx` | passed `onResolve`, expected `"accept"` | `onDismiss`, id only |
| `…/🪞️agent-shell-state/🧪️tests/🪝️port.test.ts` | stale test title | renamed |
| `M/🔌️plugin/🧵️instance/🖼️render/📥️staging/📜️history-view/🦀️.rs` `dismissed` | rows × conflicts × ids in every patch | two hash sets, one pass |
| `M/🏪️store/🔄️sync/{🖥️native,🌐️wasm}/🎭️actor` `status()` | `pending_mutations` counted only batches in flight; a lost link requeues them into `outbox`, so offline it read 0 and no count or line could show (React counts them) | adds `outbox.len()` when a hub is configured. Outside my area; done because the sentence below depends on it |

## Added on the coordinator's request: the status line while changes are not on the server (as built, please check)

- Keys `ui.sync.heldHere.{keptOne,keptMany,openOne,openMany}` (en, de; texts verbatim from the request, singulars formed alike). Nested under `heldHere` because two variants times singular/plural.
- Shown instead of "N pending" only while the link is `connecting` or `backoff` and `pendingMutations > 0`. While live, and for folder documents (`detached`), the line is unchanged: "sent when the connection returns" would not be true there.
- React (`S/🔄️ShellSync/🟦️.tsx`): `kept` unless `writeFailure.code === "edit-not-stored"` (IndexedDB outbox, `🏪️store/👷️worker/📮️hub-outbox`; signed out or a failed write gives `open`).
- wgpu (`W/🔃️sync/⚙️settings-and-dock-persistence/🦀️.rs`, vocabulary `sync.heldHere.open*`): a row in the sync panel, always the `open` variant. The footer pill is unchanged (too short for a sentence).
- **Native is `open` even with a folder.** `🏪️store/🔄️sync/📤️hub-outbox` (`HubOutbox`) is referenced by nothing outside its own module and tests, and the native actor refills `outbox` from memory only. The request assumed "native with folder" persists; I found no resend after a restart.
- Tests touched: ShellSync component (one new expectation), saved-state derivation (new field).

(The German of these sentences was changed to "Lass" by the coordinator afterwards.)

## Added second: the blocked state (complete gesture held by an earlier change; as built, for reviewer 5)

- One list, one flag: `HistoryWaitingGesture.blocked` (Rust with serde/value default, TS optional, schema optional). Blocked rows carry `arrived = expected = operations`.
- Store: `blocked_gestures()` on `StoreLog` and its delegate; `history-view` chains it after `waiting_gestures()`.
- Kernel: `HistoryWaitingLine.blocked`; same 500 ms grace; never `incomplete`, so no 15 s wake either. New notice `sync.gesture-blocked` (132 rows in all three tables). React adds `data-semio-history-waiting="blocked"`; wgpu needs no change beyond the kernel.
- Unknown sender in German reads "Eine Änderung **von** einer anderen Person wartet auf eine frühere Änderung.", not the requested wording without "von": it goes through the same `{name}` template as the waiting and incomplete lines, which read "von einer anderen Person".
- Laws first in the multiuser-notices corpus (two clock cases, two texts, `blocked` on every line); TS law 4/4, framework-notices 5/5 and the Python oracle ok. The Rust law and the store wiring have not been compiled or run; no store-level law for the delegation was added (the split itself has a causal law by reviewer 1).

## Doubts and open items

| Item | What decides it |
|---|---|
| **App channel version stays 26 although `DismissConflict` lost a byte.** The repo's rule (`🧑‍💻dev/🔖️channel-version/📌️pin`) is: a wire change bumps the number. A stale guest is admitted and then fails to decode this one command. | Bump to 27 at landing: pin, then `channel-version generate --guest` in the landing window, derived digests by their owners, component re-describe. Not done in the stage (about 50 consumer files). No layout hash is involved |
| `M/🌉️mcp/🧬️schema/🔣️.json` lacks all history/state shapes (live too), so the history-tools Ajv test cannot pass | `repo run @semio-tech/framework-os-mcp-rs:schema-mirror` after landing |
| Without a hub the actor is the constant `local`: two people on one folder are each told of the other's dropped edit as their own (already in `refused-gesture-message.md`) | a persisted actor identity |
| `authors_edit` still refuses `DismissConflict` to a read-only hub member, though dismissing changes only the local record | product decision |
| wgpu re-reads the conflict roster after every dispatch while a conflict is open (`W/🔀️actions/🎬️shell-actions/🔄️backbone-and-check-in`) | measure; or re-read only when a warning or error arrives |
| wgpu waiting line advances from the pump; if the shell idles it may appear late (`HistoryWaitingClock::next_change_ms` is not used to schedule a wake) | run it |
| React "kept" is wrong if a React shell ever shows a native actor's status | no such path found by reading |
| `🔌️PluginRuntime/🧩️module-loader` and `🚚️handle-turn-drive` import `🛰️runtime-singletons/guest-blob-effect.ts`, which does not exist in live (not part of this stage; probably in flight) | owner of that change |

## Checked, no finding

Notice tables: Rust 132 = TS 132 = fixture 132, same order and texts. `waiting`/`dismissed`: Rust struct (serde, value, retirement), TS type, projection, JSON schema, wgpu fold; no hand-written codec of `HistoryPatch` exists; every literal outside uses `..Default::default()`. One verb `dismiss` in the effective tree; MCP tool keeps scope authorization, asks no approval. Once per edit and session. Accessibility of the waiting line: polite, atomic status that exists before its text, no focus move.

## Trial merge (stage base as ancestor)

8 files are shared with each of integration-7 and integration-8; no delete/modify clash.
- `🧰️framework/📦️packages/🦀️rust/🦀️.rs`, `📚️I18n/🟦️.tsx`, `🧳️wasm-program-exchange/🦀️.rs`: those stages were built on **older bases**. Using the newer stage base as ancestor silently drops newer live lines (for example `FileDropPort`). Merge with their own base.
- `🧳️wasm-program-exchange`: their files are CRLF, live is LF. Conflicts as a whole file; clean after normalising.
- `📦️packages/🦀️rust`: with their base, 2 trivial conflicts (both add names to the same `pub use` lines): take the union (theirs adds `action_arg_declarations`, `recordable_args`, `ViewHostClock`).
- `I18n` with integration-8: clean. With integration-7 its base could not be found, not verified.
- The other 5: clean.

## Run

- Every staged TS/TSX transpiles and every JSON parses (103 files).
- The 7 edited Rust files parse (rustfmt on copies).
- Bun, one at a time, on a bundle that substitutes staged files and fixtures (test stubs for `?raw` imports and the missing `guest-blob-effect`): multiuser-notices 4/4, framework-notices 5/5, merge-notice 3/3, agent-shell-state 70/70 and 4/4, agent-artifact-route 36/36, ShellSync 40/40, saved-state 15/15, ChromePanels 21/21, app-channel codec 96/96. Python oracle of multiuser-notices: ok.

## Read and not read

Read: every changed hunk of my area except long generated fixture blocks. Not read: store, replication, db, hub (other reviewers); the Rust tests of plugin and wgpu only where they changed.

## Compile first

1. `semio-framework-kernel-history` (tests) 2. `semio-framework` (facade) 3. store sync (native and wasm32) 4. plugin crates: reactor app, runtime instances, exchange, instance 5. mcp: schema, port, workspace, dispatch, capabilities, gateway (tests too) 6. wgpu: shell-vocab, shell-history, shell-prefs, shell-session, shell-sync, shell-actions, program-bridge, then native and wasm32 targets.
