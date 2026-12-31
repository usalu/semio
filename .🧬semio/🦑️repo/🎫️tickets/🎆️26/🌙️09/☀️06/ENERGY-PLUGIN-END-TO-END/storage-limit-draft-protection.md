# Storage-limit draft protection

The previous confirmation sent a scope-wide discard using only the local user and document key. The installed predecessor can still hold a writer and make a later edit. The current storage owner now requires a specific unreplayed writer and a finite positive sequence bound before it starts a deletion transaction. It retains other writers and later rows. The storage-limit warning no longer offers the unowned revert or triggers a reload. Download last saved version, export and carry on remain available in English and German. The existing unsaved-work unload guard is retained.

This change withdraws the unsafe revert route. An in-place revert still needs a bound request that drains the exact current writer, identifies the selected edits and returns a durable outcome in both worker implementations. The current Page export and successor/old-tab browser test have not run. The old installed site has not been changed.

- Run `20261230T190245715Z-82921-7fqaf4` showed that the old data-layer operation resolved scope-only discard against a released predecessor writer instead of refusing it.
- Run `20261230T190448519Z-88886-zb4sz9` passed four tests and 40 assertions with the hash-verified predecessor outbox fragment and the current source against an isolated IndexedDB double. Scope-only and invalid bounds are refused, the selected current writer prefix is removed, and the predecessor's before and after rows and the current writer's later row survive.
- The mounted renderer passed both actual notice and saved-copy test files with 13 tests in `20261230T190534237Z-91062-paogas`, covering both languages, export, saved-copy status and the unload guard.
- The live publisher source matched app channel 29 in `20261230T190448510Z-88885-9uueh2`. The broad UI entry currently references a missing shared sphere-contact source, tracked separately as `g1-m15-694`. The focused notice uses the established direct SharedBorderRow owner import.

The known fallback adoption issue without writer-lock evidence and the predecessor's ability to append after its close are documented separately. [Predecessor custody](predecessor-open-tab-custody-20261230.md)
