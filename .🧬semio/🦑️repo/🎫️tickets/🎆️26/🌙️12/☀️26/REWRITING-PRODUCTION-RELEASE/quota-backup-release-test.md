# Rewriting quota and backup regression

The independent release test is `✏️s/🧑‍💻dev/🎭️variants/♻️rewriting/🧪️tests/🌐️release/quota-backup.test.ts`; the existing release suite was not changed. The Rewriting entry selects `trinity-rewriting` and calls `bootFrameworkOsDev`. Its browser document shell opens the `semio-local-documents` IndexedDB through `DocumentLibrary/🪝️shell/🟦️.tsx`; the browser persistence binding's archive writes run through the backbone worker's `📁️folder/✍️write/🟦️.ts` and `browserArchiveLaneV1`, which opens that same database in its own realm. The IndexedDB producer queues the checkpoint and head in one strict transaction. Quota errors from that lane become `browser-quota`, rendered by the real `BrowserSaveStateV1` with “Save as file”; `presentFile` reads the live program archive for an editor.

After a real committed baseline edit, the test installs a fault in existing dedicated workers only: `IDBObjectStore.put` throws `QuotaExceededError` solely for the active document's `heads` key in `semio-local-documents`. It requires an actual worker hit, the visible quota state, no false saved state, and an unchanged durable head revision. It downloads the failure UI's file using the browser download fallback, reopens the prior saved version in the same context, and opens the file through the real File > Open file action in a fresh context to verify the unsaved edit. The picker APIs are disabled only to select their authored download and file-input fallback; no app persistence or preview response is substituted. Worker discovery, selectors, persistence, download, import, and recovery are candidate assertions and have not yet been observed against a compiled candidate.

Final no-URL discovery `20261228T044017901Z-88320-4ntwx6` found both cases and skipped both. The independent small IndexedDB fixture runs in a dedicated browser worker using the same injected function; Chrome run `20261228T043934781Z-82315-2tvwn4` passed it and skipped the candidate case. It proved a synchronous targeted quota exception aborts the already queued checkpoint and retains the prior head in that fixture. It does not prove that the candidate's worker or UI behaves correctly.

After verifying and serving the canonical candidate, run:

```sh
REWRITING_RELEASE_URL=<verified-candidate-url> PLAYWRIGHT_BROWSER_CHANNEL=chrome repo tools exec --light bun -- test './✏️s/🧑‍💻dev/🎭️variants/♻️rewriting/🧪️tests/🌐️release/quota-backup.test.ts'
```

Repeat with the repository's WebKit browser configuration. A skipped case is not acceptance. No candidate build, publication, or Pages change was made for this test.

The dedicated-worker rollback fixture also passed on repository WebKit in `20261228T044034676Z-90357-iggh9n`. Across both release files, discovery in `20261228T044007689Z-86896-rrqqm8` found 16 cases. The full candidate suite consists of 15 cases per engine; the independent fixture is enabled separately with `REWRITING_QUOTA_FIXTURE=1`.
