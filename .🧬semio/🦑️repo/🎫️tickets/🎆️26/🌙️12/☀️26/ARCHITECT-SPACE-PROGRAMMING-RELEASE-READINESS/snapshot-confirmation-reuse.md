# Snapshot confirmation inventory

The 1,280 MB release attempt reached the 208,896-file checkpoint before the memory guard stopped its 1,289 MB process under swap-churn danger (20261229T200849417Z-70125-yc1ke5, bounded inspection 20261229T202213981Z-45772-0kjbi5). No source digest was sealed. The late stop prompted a review of the copy-to-confirmation transition. The receipt does not identify a particular allocation.

Once the copied file stamps exactly match the last complete inventory, the next observation confirms that inventory directly with the existing streamed path, file stamp and directory roster checks. An unchanged tree reuses its inventory and skips the redundant path array and map walk. A concurrent edit triggers the normal fresh inventory within the same bounded round. Ordinary cancellation, refusal, retry cleanup, sorted output and maximum round behavior continue to apply. The test verifies reuse by comparing the actual roster received by the existing callback.

The neutral fixture covers a quiet tree, changed and added files, and removed files. An independent SQLite query derives the final rows, and the test compares actual captured bytes and ordering to those rows. The two changing cases initially observed a new roster allocation at confirmation (20261229T202407667Z-49331-p2ssqk). The resolved confirmation, churn, digest and cancellation suite passed 13 tests and 785 assertions (20261229T202455770Z-50751-j0d0r0). The next managed release is 20261229T202503066Z-51051-b339w9 at 1,536 MB. Production peak memory and wall time remain unmeasured.

The confirmation also preserves the existing retry policy for actual source and filesystem errors. Only the comparison’s private inventory mismatch result triggers a fresh roster in the same round. An authored regression for an explicitly non-retryable source error initially resumed through a fresh roster (20261229T203119585Z-79355-24s5yj). The corrected snapshot, namespace and retention batch passed 18 tests and 816 assertions (20261229T203207957Z-83199-y4ywt4).

The focused TypeScript check with strict null checks passed for the inventory owner and regression source (20261229T203243402Z-85875-bav8cu).
