# Alignment audit, 27 December 2026

Backups of the 13:14 and 14:00 replacements compared with the live tree: 63 files. A (superseded) 45, B (local work lost) 16, C (unclear) 2.

Evidence: diffs, content hashes on eight peers (peer-versions.py), ticket notes, a `tsc --noEmit` over the replaced TypeScript files and their imports, and tests.

## Verification

The backups also lie in `~/semio-alignment-backup-2026-12-27` (same relative paths). After the second pass: link check 2407 modules, 0 problems; all earlier restores present.

- `link-problems.sh`: 2407 modules, 0 problems.
- Ticket checks: 27 of 33 pass. Failing: browser-host-contract, camera-ownership, contribution-command, plugin-worker-capability, renderer-hosted-contributors, renderer-shell-loader (each asserts an older API or fixture).
- Folder hub durability 18/18, World3d stage 7/7, linked-artifact bridge 20/20, scoped page, snapshot binding, browser pages, kept read: pass.
- Vitest, NodeGraph outline: 11/12 and 3/4. EventFeed accessible entry: 1/2 (expects synthetic key events on a native button). The failing outline cases ("routes unchanged rows", "pages connections") read as independent of the restored disclosure, but were not run without it; the paging case expects the pager to be the first tab stop, which the disclosure now is.
- Not verified: EventFeed layout (no Chromium), other NodeGraph Vitest suites, a browser run.
- A second `tsc` after further files arrived was stopped by the memory warden at 4.5 GB.

## Browser folder protections (second pass)

The live interface is kept. Each protection was missing from the live design before it was ported; `🌐️browser/🧪️tests/protections.test.ts` (cases `protections.json`, schema `🧬️schema/protections.schema.json`) failed 9 of 13 before and passes 13 of 13 after. The peers' newer browser folder test, run from a temporary copy that was removed again, passed 10 of 10 before and after the ports (not rerun after later unrelated edits).

| Protection | Live design before | Result |
|---|---|---|
| Abort signal of a save | Not covered: a transaction already admitted cannot be stopped. `release()` now fences a save whose document closed before the commit (423). | Signal NOT ported: needs a new parameter on `BrowserFolderV1.request` and `BrowserDocumentRecordsV1.commit`. |
| Single-revision reads | Not covered (`head` then `archive`, `heads` then `events`, separate transactions). `removeIfUnchanged` already compares atomically. | Ported without interface change: head is read again after the archive, events again after the heads; up to 8 attempts, then the request fails. |
| Newer format inside the commit | Not covered (checked before, in another transaction). | Ported into the IndexedDB `commit`. |
| Claim and release races | Not covered: a claim granted after `release` kept the lock for a closed document. | Ported. |
| Byte length | Only in `captureSavedCopy`. | Ported to the folder read and `read()`. `read()` now answers nothing for a damaged or newer-format copy, as the backup did, so such a copy cannot be downloaded through it. |

Abort signal, affected callers if it is added (an optional parameter would keep them compiling): `folderRequest` in `📁️folder/✍️write` (the production save), the guest recovery hook and backbone event messages that call `request`, the `commit` caller in `browserFolderV1`, and the test doubles of `BrowserDocumentRecordsV1`.

`🌐️browser/🧪️tests/🟦️.test.ts` on this Mac still uses the old `catalog`/`read` interface (2 pass, 11 fail); the fleet has a newer version of that file, which was not taken over. `member-limit.test.ts` was moved to the live interface and passes 2 of 2.

## Fault encoder

`encodeFaultPack` is typed for the completion fields only, but the wire is the diagnostic `Fault` (`origin`, `code`, `severity`, `scope`, `retryable`). Both scoped page callers now build a value that `satisfies Omit<Fault, "retainedProgress">` with `scope: {}`, as the linked-read refusal does. A `tsc` that includes both reports no error in them.

## Open

- Decide whether the save abort signal gets an optional parameter (rows 10/11).
- Only Vitest suites named above were run; the other Vitest suites beside replaced files (for example Canvas2dHost, Interpreter) were not, and row 23 shows they can still reveal a loss.
- `browser-documents` component test: 14 of 16; the two failures expect the detach that the in-place New replaced (row 23).
- Type errors not caused by the backups remain (for example `moveView` in Canvas2dHost, `rowHeaders` and `header` in the table contract, ShellState in shell).
- Peers still hold the versions without these restores; another alignment run must not take them.

## Files

Paths are relative to the repository.

| # | File | Class | Reason | Action |
|---|---|---|---|---|
| 1 | `🧰️framework/🔨️modules/♾️infinite/🌍️world/🎨️r3f/📷️camera-view/📏️clip-planes/🟦️.ts` | A | Deliberately replaced: ownership is now per operation (file camera / projection transition); gizmo viewport uses it. One consumer (World3d stage) still passed the old two arguments and would have thrown. | Adapted rig/stage to "file-camera". Both clip-planes test folders and camera-ownership-check still expect the older APIs. |
| 2 | `🧰️framework/🔨️modules/🔌️plugin-module/🌎️hub-source/🧬️schema/🛰️scoped-proxy/🔣️.json` | A | Later peer batch of the schema (responseChunkBytes, maximumBufferedBytes), as recorded in wgpu-scoped-relay-recovery.md; relay check passes. | none |
| 3 | `🧰️framework/🔨️modules/🖱️ui/🎨️styling/🏗️builder/🌐️vite/🪝️playground-stubs/🟦️.ts` | C | Backup prefixes "_" to stub keys that start with "."; live and HEAD do not; one peer (m08) has a third version; no test or note. | listed |
| 4 | `🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🖌️render/🟦️.ts` | A | Backup only adds uiTest.select; no type error for any consumer in the checked graph. | none |
| 5 | `🧰️framework/🔨️modules/🖼️canvas/🎨️react-renderer/🟦️.tsx` | A | Live contains the backup and adds stalled-frame and interrupted-pointer handling. | none |
| 6 | `🧰️framework/🔨️modules/🛂️manifest/🏷️plugin-tags/🟦️.ts` | A | Validation now comes from the manifest schema (stricter). | none |
| 7 | `🧰️framework/🔨️modules/🛂️manifest/🤖️generated/🪪️manifest/🟦️.ts` | A | Older generated output (20 December). | none |
| 8 | `🧰️framework/🔨️modules/🪢️wire-contracts/📦️archive/🟦️.ts` | A | Docstring only. | none |
| 9 | `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/📁️folder/✍️write/🟦️.ts` | B | Lost: member byte limit before writing, refusal of an invalid archive without retry, copy of the caller bytes, retirement checks (browser-folder-member-limit.md). Archive lanes of the live version are newer. | Restored into the current file (which another process was also editing). Durability suite 18/18. The abort signal to the browser folder belongs to rows 10/11 and is not restored. |
| 10 | `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/📁️folder/🌐️browser/🗄️indexed-db/🟦️.ts` | B | Lost: newer-format refusal inside the commit transaction (ported), abort signal into the commit (not ported). Live interface kept; see "Browser folder protections". | Ported into the live interface. |
| 11 | `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/📁️folder/🌐️browser/🟦️.ts` | B | Lost: single-revision reads, claim and release race fixes, byte-length check (ported), abort signal (not ported). See "Browser folder protections". | Ported into the live interface. |
| 12 | `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/⌨️editor-input/🟦️.ts` | A | Live is a newer superset (nearest input owner, control selector); editor-input-check passes. | none |
| 13 | `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️LanguageSwitch/🔣️.json` | A | Live adds the label key used by the new language switch. | none |
| 14 | `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️LanguageSwitch/🟦️.tsx` | A | Deliberately replaced by the button group; same props and consumer. | none |
| 15 | `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🖼️picture/🟦️.tsx` | A | Replaced by the shared picture-delivery hook (coordination-2026-12-27.md). | none |
| 16 | `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⚡️host-effects/🗿️artifact-request-effect/🌉️bridge/🟦️.ts` | A | Moved to the per-root core.documents API; bridge tests pass 20/20. | none |
| 17 | `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⚡️host-effects/🟦️.ts` | B | Lost: cancellation signal of readKept (kept-read supports it). | Restored. |
| 18 | `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📋️panel-hosting/🔶️brand/🟦️.tsx` | B | Lost: data directory passed to shellBrowserDocumentsV1 for the save badge (browser-document-writer-custody.md). | Restored. |
| 19 | `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📤️document-transfer-tabs/🔶️scope/🟦️.tsx` | B | Lost: cancellation signal of readKept in linked reads. All other differences are newer in live. | Restored. |
| 20 | `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📨️window-invocation/🟦️.ts` | A | Docstrings only. | none |
| 21 | `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🔒️identity-document-ports/📎️hub-port-and-document-backbone/🟦️.ts` | B | Lost: scoped page authority handed to the document port. scoped-page-server.ts exists only on this Mac. | Restored. |
| 22 | `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🖱️shell-actions/🧭️input-funnel/🚀️program-dispatch/🔣️.json` | A | Older wording and code (24 December); live adds a schema id. | none |
| 23 | `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🗃️browser-documents/🟦️.tsx` | B | Lost: a delayed availability answer of a previous folder could overwrite the current one (missed in the first pass; the component test beside it showed it). The other differences are newer in live. | Restored. |
| 24 | `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🗄️shell-uri-documents/🔸️open-document/🟦️.ts` | B | Lost: hub data directory passed to shellBrowserDocumentsV1. | Restored. |
| 25 | `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🗄️shell-uri-documents/🟠️close-document/🟦️.ts` | A | Binding release moved to core.documents; the browser-folder auto-attach guard was since replaced by a newer guard in live; detach-many is unused since row 23. | none |
| 26 | `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🗄️shell-uri-documents/🟦️.ts` | A | Follows row 25. | none |
| 27 | `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🚀️plugin-lifecycle/🧱️lifecycle-state-and-install/🟦️.ts` | A | Live adds selection intent and expected module checks. | none |
| 28 | `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🟦️.tsx` | A | Live moves to InteractionSelectionContextV1 and per-root documents. | none |
| 29 | `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/📦️original-port/🟦️.ts` | A | Live accepts larger stills and sized previews; document-originals provides them. | none |
| 30 | `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🔶️scene/🟦️.tsx` | A | Live owns the original port through a ref and uses editorOwnsEscape. | none |
| 31 | `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🖍️layer-paint/🟦️.ts` | A | documentOriginal comes from the scene node type; no type error. | none |
| 32 | `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🗂️layers-session/🟦️.ts` | A | Live holds the full preview/original design. | none |
| 33 | `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🟦️.tsx` | A | Live is newer. It expects moveView from the scene hook, which the local scene file does not return (type error, not caused by the backup). | reported |
| 34 | `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🪝️shell/🟦️.tsx` | A | Per-root documentsForShellV1 replaces the module singletons; epoch-fenced writers replace the per-opening holders (🪪️holders.ts and replacement.ts are now unused); the editor cover replaces the key swallow. | none |
| 35 | `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📡️EventFeedHost/🟦️.tsx` | B | Lost: entry without a timestamp is shown without a time. | Restored. |
| 36 | `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🤫️commit-order/🟦️.ts` | A | Fleet version with followUpUnitsV1, which live consumers use; backup was a reduced stand-in. | none |
| 37 | `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🧩️module-loader/🟦️.ts` | B | Lost: scoped page server, refuser and snapshot-blob registration. The live turn drive still calls scope.scopedPages, so every host effect would have thrown. | Restored next to the newer plugin activity tracking. |
| 38 | `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🪢️handle-scope/🟦️.ts` | B | Lost: scopedPages scope field and release of snapshot and page custody per instance. | Restored. |
| 39 | `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph/♿️outline/🟦️.tsx` | B | Lost: visible, keyboard-reachable outline disclosure (graph-outline-keyboard.md). Blocked-node problems in live are newer. | Restored into the newer outline; ticket test passes. |
| 40 | `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph/🟦️.tsx` | B | Lost: language prop of WasmGraphSurface (graph-session-failure notice). Clipboard menu and problem announcements in live are newer. | Restored. |
| 41 | `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph/🧰️graph-core/🟦️.ts` | B | Lost: picks and hover use the granularities the scene declares. Architect declares "entity"; live sent "node". | Restored; added graph-granularity-check.test.ts. |
| 42 | `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🧪️tests/📊️table-picks/🟦️.tsx` | A | Fleet test revision that matches the newer table; drops the first-click focus cases. | none |
| 43 | `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🧱️node-tree/🟦️.tsx` | A | Newer table (row headers, held input, RTL); first-click focus is inline. | none |
| 44 | `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/💾️saved-state/📏️document-size/📤️content-export/🟦️.ts` | A | Same action, own labels (content-export-owner.md). | none |
| 45 | `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/💾️saved-state/📏️document-size/🧮️archive.ts` | A | Same checks, computed without encoding first. | none |
| 46 | `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🧩️contributions/📨️command/🟦️.ts` | A | Stricter contract; the Process3D manifest declares entries as an array of objects. The two ticket fixtures predate it. | none |
| 47 | `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🧩️BlockListHost/🗃️palette/🟦️.tsx` | A | Live adds the scroll region. | none |
| 48 | `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/📦️distribution/🗜️cores/🚿️bounded-input/🟦️.ts` | A | Older revision shared with m08: seven peers use 16 KiB slices. The test beside still asserts 64 KiB and fails. | reported |
| 49 | `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/✅️catalog-verification/🧬️descriptor-pair/🟦️.ts` | B | Local-only work (the case that started this audit). | Already restored before the audit. |
| 50 | `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🌎️hub-source/👷️capability/🔣️.json` | A | Capability literal moved into the hub-source schema (plugin-worker-capability.md describes the stand-in). | none |
| 51 | `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🌎️hub-source/👷️capability/🟦️.ts` | A | Real capability owner replaces the stand-in; its tests pass. The ticket check uses the old literal. | none |
| 52 | `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🎮️playground/🧭️session/👓️reading/📸️cut-check.ts` | A | Reconstruction (cut-check-recovery.md) replaced by the fleet original; the version comparison is gone with it. | none |
| 53 | `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/⚙️engine/🧭️omission/🕸️graph-unavailable/🟦️.tsx` | A | Older inline texts replaced by the shared omission message. | none |
| 54 | `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/⚙️engine/🧭️omission/🟦️.ts` | A | Trailing newline. | none |
| 55 | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/📚️worksheet-name/🦀️.rs` | A | Live is a superset. | none |
| 56 | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/🧮️workbook-formulas/workbook-continuation.rs` | A | Backup equals HEAD; live adds a method. | none |
| 57 | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🔺️diff/worksheet-insert-inventory.rs` | A | Live is a superset. | none |
| 58 | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🔺️diff/🦀️.rs` | A | Live is a superset. | none |
| 59 | `🧰️framework/🔨️modules/🛂️manifest/🧪️tests/🏷️plugin-tags/🦀️.rs` | A | Live test is a superset. | none |
| 60 | `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/📋️plan/🟦️.ts` | A | Backup equals HEAD. | none |
| 61 | `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🗃️document/🗄️document-archive-load/🦀️.rs` | A | Same member bound predicate (archive-member-limit-owner.md), reformatted; fault wording differs. | none |
| 62 | `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪟️window-kits/📊️table/frozen-axis-test.rs` | A | Live is a superset. | none |
| 63 | `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪟️window-kits/📊️table/🦀️.rs` | C | Editable cells: backup named the draft editor after the cell label (render_draft_named); live uses render_draft and sets a description, so the accessible name is the generic one. All peers agree with live. | listed |
