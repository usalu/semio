# 🗄️ Will the shell's browser storage replace the site's service worker? (2026-12-24, read of the live tree)

**Yes for documents, not yet for the whole site.** The live tree answers document reads and writes inside the store worker, without any HTTP route. Once it is in the site's snapshot and the remaining gaps are closed, `site/storage-worker.ts` can go. No second storage was written; nothing under `🧰️framework` was edited. Read while others were editing; no build or browser run.

Paths are below `🧰️framework/🛍️products/💻️os/🔨️modules/`; `Shell/` is `📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/`.

## What the live tree has

| Need | Evidence |
| --- | --- |
| Browser data folder `/@browser` when there is no data dir and no hub | `Shell/🔒️identity-document-ports/📎️hub-port-and-document-backbone/🟦️.ts:118` |
| Folder writes and reads answered in the store worker, not fetched | `🏪️store/👷️worker/📁️folder/✍️write/🟦️.ts:34`; change watch `…/📁️folder/🟦️.ts:150-154` |
| One writer per document (Web Locks), atomic writes, 423 follower, 507 full, newer format never overwritten | `…/📁️folder/🌐️browser/🟦️.ts:40-200`, `…/🗄️indexed-db/🟦️.ts:85` |
| Autosave from the first edit | `Shell/🗄️shell-uri-documents/🟠️close-document/🟦️.ts:352-378` |
| List, rename, delete, download (raw stored bytes for a document that does not open), EN/DE states incl. no storage and unreadable, persistence request, unload guard | `Shell/🗃️browser-documents/🟦️.ts`, `…/🟦️.tsx:103-118`, `Shell/🟦️.tsx:225-250` |
| Pictures of a folder document are held in the browser blob store | `…/📁️folder/🫧️images/🟦️.ts:19-28` |

## Missing for dropping the service worker

1. **The site's snapshot does not have it.** `~/.frz/site-1223e/src/…/👷️worker/📁️folder/` has no `🌐️browser`.
2. **The site build switches it off.** `site/build.mjs:12` sets `S_DATA_DIR`, which `🧑‍💻dev/🏗️builder/🌐️vite/🟦️.ts:266` compiles into `VITE_S_DATA_DIR`. The build must leave it unset (and `finish.mjs` then needs no path rewrite to `/documents`).
3. **Page code still fetches `/semio-backbone` for folder documents**, which a static host answers with 404:
   - `Shell/🚑️guest-recovery/🪝️hook/🟦️.tsx:72`: `stored` is false, so after an engine restart a document not held by the program counts as `nothing-stored` (`Shell/🔗️document-rebind/🟦️.ts:36`).
   - `Shell/📤️document-transfer-tabs/🔶️scope/🟦️.tsx:378`: the save read-back gets nothing from the route; whether the worker's archive event covers it was not verified.
   - `Shell/🗂️local-documents/🟦️.tsx:12`: the kept-documents dialog shows no change time.
4. **Paged blobs still use HTTP.** `🏪️store/📦️blob/📄️pages/http.ts:38-75` (used by `📺️renderer/…/🔌️PluginRuntime/🛰️runtime-singletons/blob-page-effect.ts:37,112` and `snapshot-blob-owner.ts`) PUTs and GETs `/semio-blob`. Without the service worker these fail on a static host. Whether the BIM editor issues such effects was not checked.
5. **Wanted blobs are slow without the route.** `🏪️store/👷️worker/🫧️blob-transfer/🙋️want/🟦️.ts` tries the route, then waits for a hub answer (8 s timeout) before reading the local store.
6. **Documents already saved on the site** are in the service worker's database `semio-site`; the shell uses `semio-browser-documents`. Nothing carries them over (no users yet, so none is proposed).

## Recommendation

Keep the service worker for the current 1223e site. For the next snapshot: unset `S_DATA_DIR`, have the owner of the shell storage close 3 and 4, check in a browser, then delete `storage-worker.ts`, its test and the page start script in one step. Do not run both for documents: with `/@browser` the worker's document route is never asked, only its picture route.
