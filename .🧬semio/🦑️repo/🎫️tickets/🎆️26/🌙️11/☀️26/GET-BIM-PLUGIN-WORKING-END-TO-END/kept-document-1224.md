# Keep an unreadable stored document and go on (2026-12-24)

Tree: `/Users/ueli/.frz/site-1223e/src`. Patch: `kept-document-1224.patch` (beside this file). Not built, not tried in a browser.

## Design
- The notice of an unloaded folder document offers, first, **Keep the stored file and go on here** / **Gespeicherte Datei behalten und hier weiterarbeiten**.
- Steps: read the stored entry → write it to `<documentId>.kept-YYYY-MM-DD[-n]` (UTC day) in the same folder → read it back and compare → read the shown document (with everything gathered since) → check the target is unchanged → write it → attach with `programHoldsDocument: true` (merge, so later edits are written too) → remember the folder binding.
- A kept name is never written over. An entry already holding the very same bytes is reused.
- A failure before the last write leaves every stored entry as it was; the row says so and the action stays. A kept copy made before the failure remains.
- If the shown document has another identity than the stored one (a program that mints a new one per visit), it is stored under its own identity. The old entry stays beside its copy (the folder protocol has no delete) and its remembered binding is forgotten. Whatever the new identity already stored is kept aside the same way.
- If the write worked but attaching did not, the row says so and offers "Load again".
- Stored bytes that are no document archive at all (status `folder-unreadable` plus a successful read that does not decode) now raise the same notice.
- "Save a copy" meant the shown document, not the stored one. It now reads **Save a copy of what you see** / **Angezeigtes als Kopie speichern**.
- Dev/desktop folder server: reads no longer validate the bytes (the client decodes them), and writes under a kept name are stored unvalidated. All other writes are validated as before.
- Static site: the same folder protocol, answered by the site's `storage-worker.js` from IndexedDB `semio-site`. That worker is not in this tree; its deployed bundle was read, and its rule (an existing entry is written only by a client that read its latest version) is what the test folder models.

## DOM hooks
- Container: `[data-semio-unloaded-documents="<rows>"]`, `role="alert"`.
- Text: `[data-semio-unloaded-state]` = `failed` | `cancelled` | `keeping` | `keepFailed` | `kept` | `unattached`.
- Kept name: `[data-semio-unloaded-kept="<id>.kept-YYYY-MM-DD"]`.
- Buttons: `button[data-semio-unloaded-action="keep" | "download-kept" | "copy" | "reload" | "dismiss"]`.
- Download name: the kept id with other characters replaced by `-`, plus `.semio-archive`.
- After the choice and a reload there is no `[data-semio-unloaded-documents]`.

## Files (under `🧰️framework/🛍️products/💻️os/`)
`…/ShellHost` = `🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost`
- New: `…/ShellHost/🚫️unloaded-document/🗄️keep-stored/` (`🟦️.ts`, `🏷️name/`, `🧪️tests/` with `🟦️.ts`, `🧫️fixtures/`, `🫙️folder/`, `🐚️shell/`).
- Changed: `…/ShellHost/🚫️unloaded-document/` (`🟦️.ts`, `🪧️notice/`, `🧪️tests/`), `…/ShellHost/🧵️backbone-worker/📬️document-event-messages/`, `…/ShellHost/🔒️identity-document-ports/` (two files), `…/ShellHost/🗄️shell-uri-documents/🟠️close-document/`.
- Changed: `🔨️modules/🧑‍💻dev/🔌️vite-plugins/🗄️backbone-storage/`, the React target's vitest config, `📦️packages/🟦️typescript/` (`📜️script.ts`, `📋️project.json`).

## Results (bun binary, one suite at a time)
| Suite | Result |
| --- | --- |
| keep-stored (`bun test`): naming, two and three files on one day, other identity, six ways a move fails, desktop folder bytes | 14 pass |
| keep-stored shell flow (vitest): unreadable + choice + edit + reload for both identities, undecodable bytes | 3 pass |
| unloaded-document, folder-archive-owner | pass |
| document-observer | 5 fail, same names before the change |
| backbone store worker | 23 pass |
| worker law suites (folder watch and others) | 87 pass, 16 fail, same names before the change |
| folder-read-back / folder-archive-persistence / document-archive-load-host / attached-document-replacement / document-port-control-turn | 12 / 3 / 4 / 4 / 9 pass |

Failing before and after: document-observer "active acknowledged observer also dispatches", "typed write failure reaches observer and ordinary status", "pending status is not durable", "unobserved active client dispatches", "delivers unchanged archive bytes to the observer and real ordinary archive bootstrap". The 16 worker law failures are all "backbone-worker offline resilience" (hub and execution target) plus "wire bridge > stampSession fills color/surface from actor state, overwriting whatever the caller set".

`tsc` over the changed files: one error, in an unchanged line of `🚫️unloaded-document/🧪️tests/🟦️.tsx` (corpus cast).

## Open points
- `canonical-bootstrap-folder-mirror-check` (uses the changed dev storage) was not run.
- `node_modules` of this tree resolves `@semio-tech/*` to the live repository, so the tests used those packages from there.
- Not covered: hub documents, and the native (wgpu) renderer's own folder persistence.
- The download is offered until the notice is hidden or the page reloads. On the static site the kept entry also shows on the saved-copies page.
- The move itself has a busy state but no cancel.
- Another worker changed the UI React vitest config in this tree during the work; it is not part of the patch.

## Port to the live repository and `~/.frz/ccx` (2026-12-24)

- Merged per file (three-way: tree, the site's before-copy, the site). Kept each tree's newer save-hold and read-back code; hand-resolved the unloaded notice call, the removed `flushShellNotesRef` and, in ccx, the test list.
- Live only: the browser data folder (`/@browser`) is answered by browser storage, not a server route, so `keep-stored` gains `browserStoredDocumentsV1` and the handler picks it by path. Each request hands the writer lock back; a write waits up to 2 s for the closed document's worker; a tab that keeps writing refuses it and nothing changes. Two more laws. ccx has no browser folder.
- ccx's React test list no longer named the unloaded-document notice laws; they are listed again beside the new shell law.
- ccx patch: `kept-document-ccx-1224.patch` (beside this file).

| Suite | live | ccx |
| --- | --- | --- |
| keep-stored (bun) | 16 pass | 14 pass |
| browser folder (bun) | 9 pass | not present |
| folder-read-back / archive-persistence / archive-load-host / attached-replacement / port-control-turn | 13 / 5 / 4 / 4 / 9 pass | 13 / 3 / 4 / 4 / 9 pass |
| backbone store worker | 23 pass | 23 pass |
| worker law suites | 104 pass | 104 pass |
| shell, notice, archive-owner, observer (vitest) | 29 pass, 4 fail | 20 pass, 5 fail |

The vitest failures are all `document-observer`: the four status laws in both trees, and in ccx also "delivers unchanged archive bytes to the observer and real ordinary archive bootstrap" (its test entry has no `persistenceBindings`; live's has). The names failed in the site tree before the change; no separate before-run was made in these two trees. `folder-archive-owner` is not in ccx's test list, so it did not run there. `tsc` over the changed files in both trees: only the unchanged corpus cast in `🚫️unloaded-document/🧪️tests/🟦️.tsx`.
- Another worker was rewriting the React vitest config in all three trees during the port: check that the two `🚫️unloaded-document` lines are still listed before relying on those laws. The site patch (`kept-document-1224.patch`) carries that worker's `⏳️fit-arrival` line; it is not part of this change, and the duplicate it caused in the live list was removed.
