# Writer claim without Web Locks

When the browser supplied no Web Locks, the tab handover service synthesized a held lock. Two tabs could both report editor and each advance the store epoch, fencing the first writer without an actual handover. Browser custody already requires the exclusive lock, so the resulting editor claim was not a usable persistence authority.

A claim now raises the existing BrowserCustodyUnavailableV1 before changing the store epoch if Web Locks are absent. The shell's existing startup handler treats this error as unavailable storage and starts its explicitly unstored editor. This change does not claim a lockless persistence fallback or a live multi-tab browser run.

The language-neutral two-tab case and independent SQLite expectation reproduced two editor claims instead of unavailable (20261230T044535375Z-7905-di64fc). After the fix, the case also checks takeover and zero claim calls. The focused case plus guard, cooperative handover, and late-save suites passed 16/16, 168 assertions (20261230T044609135Z-28498-0mbvze).

## Normal startup and storage authority

Normal Draw browser entry already rejects missing Web Locks in openBrowserStorageWithAuthorityV1 before opening the persistent store or creating the tab service. The handover correction above therefore closes a direct port invariant; the dual-editor result was not proven reachable through normal app startup. The existing startup fallback creates an unstored editor. A mounted React save-state test now exercises that production startup path without navigator.locks: it checks the actual unstored state, visible browser-unavailable status and Save action, and beforeunload protection, with no startup archive load/write. It passed 1/1 (20261230T044856904Z-28816-jm0zbn). The editor and component are mounted with a controlled app handle and jsdom; this is not a full native or browser end-to-end run.

The application’s browser session is the sole production store.claim caller through the handover service. Archive write admission additionally requires a live custody permit issued inside the exact exclusive Web Lock. A real memory-backed Store test shows a released permit cannot write and the prior archive remains intact when locks are absent; together with the existing custody suite it passed 34/34 (20261230T044929456Z-49305-7yaqur). The low-level Store claim method itself is not a public lock proof; its normal application caller is guarded as described above.
