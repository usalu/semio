# Browser checkpoint and committed head verification

The mounted browser archive lane calls `BrowserStoreV1.read` in the same store used by the local library. A memory-port reproduction replaced revision 2's six-byte checkpoint and its own digest with a different six-byte archive. Before the fix, the normal read returned those bytes as the current, unrecovered revision even though the committed head retained the original digest. The independent SQLite and Node digest oracle instead selected verified revision 1. The original source failed the new regression in `20261229T153849767Z-18767-quu47x`.

The normal direct-read path now checks the committed digest, length and save time against the checkpoint before verifying its bytes. The recovery scan applies the same check to any current revision it encounters, accepts only independently verified older checkpoints, and records the recovery marker only if the damaged head still matches in the write transaction. Preview snapshots and opening proof use the same head comparison. The normal direct path still avoids scanning older checkpoints, and reads expose the actual committed revision for subsequent write concurrency.

The neutral fixture includes an internally consistent substituted checkpoint, committed length and save-time mismatches, and the valid head. The browser-store and file-picker suites passed 23 tests and 237 assertions in `20261229T153952557Z-21024-p6jf0y`. The real Chromium IndexedDB regression was queued in `20261229T154049085Z-23353-3ji8a6`. The change is newer than the running 401a172fdb23 source cut and the installed Pages proof.

## Writer lifetime and restore custody

Restoring archive images previously passed `sourceHolder`, which the existing strict blob transaction did not consume. Previously cached or differently held bytes could therefore be promoted into the destination document. The actual blob-store port now receives its `fromHolder` option. The neutral exact holder fixture builds two real image references and independently checks admissibility with SQLite. The prior source failed in `20261229T154339606Z-29794-ata2zc`.

Purging now deletes the document's writer epoch in the same transaction as the head and checkpoint deletion. The prior epoch otherwise persisted and allowed a stale writer to recreate an unsaved document or overwrite a recreated document at the same numerical revision. Two store ports and the SQLite authority fixture reproduce both schedules, while the global writer sequence remains monotonic. The pre-fix failure was `20261229T154454680Z-33045-xk3abc`.

The mounted browser archive lane now passes the session cancellation into the strict IndexedDB write. An abort before admission or while the write is uncommitted affects the entire transaction. An already committed write still responds with its actual result and is announced, while an aborted session's revision map stays retired. The staged rollback and delayed-start refusal failed against the earlier source in `20261229T154721920Z-38409-h7aviw`. The real Chromium harness also has an authored strict transaction abort regression.

After the final source correction, 59 focused tests passed with 416 assertions in `20261229T154939245Z-43769-0ktfny`. Strict TypeScript checking passed across browser-store, archive-session and Chromium harness files in `20261229T154939243Z-43770-piu8sx`. The real browser receipt remains separately tracked. These live browser changes require a later Pages cut before they appear in the user's installed proof.

## Real browser storage checks

Chromium passed the two new IndexedDB regressions in `20261229T155906479Z-65569-f45egg` and the seven-test broader slice in `20261229T155940069Z-66826-pbjx3v`. The latter also covers confirmed reload, cross-tab write refusal, retained images and file-picker fallback. Playwright WebKit passed the same seven tests and 16 assertions in `20261229T160039193Z-69140-p90d02`. These exercised the live storage code via a dedicated browser harness.

Pinned Firefox launched with a disposable app-data path but crashed before a test page opened in `20261229T160100911Z-70025-2rzphp`. A bounded diagnostic reproduced a macOS content-sandbox initialization refusal in `20261229T160152981Z-72004-pqebfh`. That run provides no Firefox storage result. Browser protections were kept in place.

The full browser-storage suite passed 14 Chromium tests and 48 assertions (`20261229T160309458Z-76284-ar10ui`) and 13 WebKit tests and 45 assertions (`20261229T160332640Z-77981-0zyutt`). The quota override exercises Chrome DevTools explicitly and runs only on Chromium. The same test file now accepts an explicit pinned engine and retains Chromium as its existing default. Strict TypeScript checking passed after the engine selection correction in `20261229T160237043Z-73576-sbyvar`. Cleanup of the disposable Firefox home was refused by macOS only at its Downloads path (`20261229T160323261Z-77066-0pl8mp`); this scratch path is confined to the compact staging ticket's generated area.

## Saving the same bytes after a damaged head

A save used to return the committed revision from its digest alone. With a missing checkpoint, it reported success while reopening still had to recover an older revision. The Store now reads the exact checkpoint under the expected writer and revision, checks its content outside IndexedDB, then rechecks the writer, revision and head generation before accepting the no-op or appending a repair. Reference metadata commits with the final decision. Changed bytes still take the original single write transaction.

The neutral fixture compares six cases against an independent SQLite predicate, including healthy idempotence, a missing checkpoint, altered contents, an internally consistent alternate checkpoint, wrong saved time and wrong committed byte length. It reproduced the failure in `20261229T164352094Z-86864-mzglz7`. All 23 Store tests passed with 277 assertions in `20261229T164634872Z-92407-csxh8q`. Strict TypeScript passed in `20261229T164653328Z-93165-1460ul`.

The current same-digest repair passed real IndexedDB in pinned Chromium (`20261229T164747498Z-94929-84c7wl`) and WebKit (`20261229T164855598Z-97600-slhgf7`), six assertions each. Both reopened the repaired head and verified a subsequent healthy retry kept the revision.

## Duplicating an intact checkpoint

The archive library now verifies the exact saved checkpoint before acquiring copy image holds. It uses the image roster captured with that checkpoint. The final transaction rechecks the source generation, exact image roster and destination absence before appending the copy event, checkpoint and reference metadata. On a failed publish the library releases its provisional holder when the destination does not exist. This covers the failure where a missing source checkpoint previously created a catalogue entry with no archived content (`20261229T165216127Z-4534-i8hhqu`). Copy refusal leaves the original intact. The neutral tests also cover refusal after an image roster changes under a same-digest writer and cleanup after a simulated quota failure. The later malformed-checkpoint case reproduced an untyped null read (`20261229T165557660Z-12536-4k1whl`); the shared record guard now treats that shape as damaged.

The complete focused Store and library suite passed 31 cases and 328 assertions (`20261229T170305537Z-28691-tqnhkm`). The broader auto-discovered browser storage unit suite passed another 26 cases and 107 assertions (`20261229T165643032Z-13933-8i3tgn`), and strict TypeScript passed (`20261229T165643028Z-13934-c2lz4n`). Real Chromium (`20261229T170802138Z-60033-2z7xhr`) and WebKit (`20261229T170818327Z-61876-kcphvi`) each passed ten assertions covering corrupt-copy refusal, checkpoint repair, idempotent retry, an exact copy, and its reopen after browser reload.

The existing document-transfer custody suite also passed five cases and 51 assertions after the duplicate changes (`20261229T172023015Z-96819-hx9bqo`). It covers the actual portable restore, exact saved mesh roster, duplicate and purge flow across independent Store instances with cancellation recovery.
