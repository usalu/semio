# 🗄️ Review of `site/storage-worker.ts` (2026-12-24)

By reading the worker and the shell's folder writer (`store/👷️worker/📁️folder`) in `~/.frz/site-1223e/src`. No browser was run. Proposal: `storage-worker-review-1224.patch` (not applied); its law `site/storage-worker.test.ts` runs with `bun test` against a stand-in for IndexedDB (1 test, passes on the patched worker).

| Case | Finding | In the patch |
| --- | --- | --- |
| Two tabs, same document | **Lost edits.** The shell reads, compares, then writes without a precondition; both tabs can pass the check and the later write wins. The first tab then sees a different archive and takes it over. | A write replaces only the version that tab last read or wrote, in one transaction; else 409. The shell's retry reads again and reports the divergence. |
| Full disk | No loss: the transaction aborts, 507 `storage.full`. The shell shows only "the folder refused the write" and retries. | none |
| Browser evicts the storage | Documents can vanish: persistence is never requested. | `navigator.storage.persist()` |
| Connection closed by the browser | Every request fails until the worker restarts. | `onclose` reopens |
| Worker replaced or stopped during a write | No loss: the write is one transaction and the answer is sent after commit. After a restart the worker knows no versions, so the first write is refused once and the retry reads first. | covered by the law |
| Damaged archive | Not overwritten: a tab that never loaded it counts as diverged. But the user is stuck: the document neither opens nor saves, and the bytes cannot be downloaded. | fixed in source: `/semio-documents` lists every stored document with a raw download; pages with saved documents link to it |
| Page not controlled (forced reload, worker refused, private window) | Reads reach the static host (404 = "no document"), writes fail. No overwrite, but the user sees an empty document and only a write failure. | fixed in source: `site/page-start.js` reloads once, then shows a lasting EN/DE notice |

Residual with the patch: a sanity-poll read of the same tab between its own check and its write refreshes the seen version; the window is one request long. Closing it needs the shell to send the version it compared (`If-Match`), in the development server too.
