# Browser persistence for documents without a server (design, for review by the note session)

Domain-neutral. No artifact kind appears in it. It implements the coordinator's proposed design; the deviations are listed at the end.

## What is stored, where, under which key

- The existing document archive (the body of `PUT /semio-backbone`, `encodeDocumentArchiveBytes`). No second format.
- IndexedDB database `semio.backbone`, version 1, one store `documents` with out-of-line keys:
  - `folderPath\0documentId` -> `{ archive, schema, mirror? }`; `mirror` is the canonical bootstrap mirror `{ epoch, capability, state, aggregate, staged? }`.
  - `blob\0hash` -> `{ archive: bytes, mediaType }` for `/semio-blob`. Never evicted.
- Device data folder: the constant `browser:data`. Folder paths below it are answered by IndexedDB; every other path goes to the server. So local documents, the local catalog, identity and config persist through the code that exists.

## Selection (explicit, never at run time)

The vite builder defines `VITE_S_DATA_DIR` as `S_DATA_DIR`, else `browser:data` for `command === "build"`, else empty. The backend is chosen per request from the folder URI alone. A server that is unreachable keeps failing as a server; nothing falls back.

## API

`🏪️store/👷️worker/📁️folder/🌐️browser/🟦️.ts`

```ts
BROWSER_DATA_DIR_V1 = "browser:data"
isBrowserFolderPathV1(path): boolean
folderFetchV1(url, init, options): Promise<response>          // server fetch, or the browser endpoint for browser:data
createBrowserFolderEndpointV1(store: BrowserFolderStorePortV1, announce): (url, init) => Promise<Response>
indexedBrowserFolderStoreV1(factory) / memoryBrowserFolderStoreV1()
withFolderLockV1(path, documentId, run)                        // Web Locks; runs directly where absent
watchBrowserFolderV1(path, changed): () => void                // BroadcastChannel "semio.backbone"
```

Same status codes as the dev server: GET 200 or 204; PUT 200; reserve 201; stage, publish, retire 204; 400 invalid, 409 conflict, 413 too large. New: 507 quota exceeded, 503 storage refused (private mode).

## Shell behaviour

- Pinned (standalone) app: the focused program's own document is attached without a gesture to `<dataDir>/os/autosave/<plugin>-<app>`; on the next boot the remembered folder is reattached and its document identity adopted. This implements `localFolderAutoPersistenceV1`, whose law and corpus already exist in `ShellHost/📎️local-folders/🧪️tests/💾️autosave` and had no implementation. A file opened from disk is remembered the same way, so it is the one reopened.
- Two tabs: the archive preflight and PUT run under one Web Lock per `(path, documentId)` (compare and set). A tab that lost the race gets the existing `external-divergence` write failure; a BroadcastChannel notice makes idle tabs read the new archive.
- Failures: the existing `writeFailure` marker, with new codes `quota-exceeded` (507) and `browser-storage-refused` (503) in English and German. `navigator.storage.persist()` is requested once from the page.
- Writes follow each published batch through the existing single-flight, newest-wins queue. There is no debounce to flush on `pagehide`; the existing unsaved `beforeunload` guard covers a write in flight.

## Added after review

- Blobs: the store worker's blob cache has no callers. The blob store in use is the paged one (`🏪️store/📦️blob/📄️pages/http.ts`, `/semio-blob`), and archives name those blobs by hash, so in a `browser:data` build it is answered from the same database and never evicted.
- More than one document: every autosaved document is also admitted to the local catalog, under the key `(path, documentId)`, so a later document never writes an earlier one. A band lists the stored documents that are not open. Only the first program instance of a page run reopens the remembered document.
- A stored archive that cannot be read, or that its program refuses, or a reopen that never settled, is marked and not reopened by itself; the bytes stay, a fresh document opens and a notice says so.
- A tab whose write lost, or that could not take the other tab's version, shows a band with "Export my version" and "Load the stored version".
- A `loadDocument` that replaces the content of an autosaved document closes that attachment first.

## Files

- new `🏪️store/👷️worker/📁️folder/🌐️browser/{🟦️.ts, 🧪️tests/}`, new `ShellHost/💽️browser-documents/`
- `🏪️store/📦️blob/📄️pages/http.ts`, `ShellHost/⚡️host-effects/📥️document-load-effects`, `🧵️backbone-worker/📬️document-event-messages`, `🔶️core`, `ShellHost/🟦️.tsx`
- `📁️folder/🟦️.ts`, `📁️folder/✍️write/🟦️.ts`, `🌉️wire-bridge/🟦️.ts` (use `folderFetchV1`, lock, watch)
- `ShellHost/📤️document-transfer-tabs/🔶️scope/🟦️.tsx` (the direct window `fetch`; remember opened files)
- `ShellHost/📎️local-folders/🟦️.tsx`, `ShellHost/🗄️shell-uri-documents/🟠️close-document/🟦️.ts`
- `🛠️ShellHelpers/💾️saved-state/🟦️.ts` (two failure codes)
- `🧑‍💻dev/🏗️builder/🌐️vite/🟦️.ts` (the define)

## Deviations from the proposal

- Selection is by folder URI (`browser:data`), fixed at build time, not by detecting an announcing server: nothing can flip while running.
- The change stream is replaced by a BroadcastChannel notice for `browser:data` paths.
- `navigator.storage.persist()` is requested in the page, because workers cannot.
- The earlier recovery-journal patch is withdrawn: with documents persisted, there is nothing to offer.

## Known limits (not solved here)

- Clearing site data or a private window discards the documents.

## Changes after landing (patches 6 and 7)

- Selection: `vite build` without `S_DATA_DIR` defines `browser:data` only when the builder is called with `browserDocuments: true`; otherwise empty. Every web-site variant sets it (today `📘️stdio-pdf` and `🗒️note`).
- The browser endpoint also answers `DELETE /semio-backbone?uri=&documentId=` (204). The dev server does not.
