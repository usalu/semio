# Portable archive read-back

The browser export route now opens the exact captured archive through its own app's reader before initiating a download. It uses a disposable app instance and the same cancellation and progress signal as capture. Apps that declare external byte files inspect those references in that same instance. The regular recovery backup path still only opens a disposable app when it needs to inspect byte files.

The incomplete implementation called a missing browser storage module. Its notice hardcoded 65,536 changes, whereas the currently authored history reader grants 100,000 operations per direction for each edit. The export path uses the reader's actual policy, including future limit changes, and reports a reopen failure in both languages. See [storage-limit-readable-audit.md](storage-limit-readable-audit.md).

In 20261227T044839254Z-72733-a1gj9a, four focused tests and 29 assertions passed for successful validation, reader refusal, cancellation during validation and pre-cancellation. Ajv validated the expected phase vocabulary. The extra disposable read-back adds work proportional to the archive's replay. Its latency on the current Pages build has yet to be measured with the in-browser release smoke after linking and building the current renderer.
