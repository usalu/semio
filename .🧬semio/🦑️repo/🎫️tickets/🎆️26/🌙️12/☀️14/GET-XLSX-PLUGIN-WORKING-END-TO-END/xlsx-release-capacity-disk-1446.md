# Release capture after disk admission

The canonical release in session 79286 waited for the enforced hard disk state to clear. Its original 768 MB command grant expired while it was waiting, after 120 seconds without a job on the grant. At 18.45 GiB free the release resumed and reached 183 dependency endpoint checks. The host warden stopped it at 791 MB resident because the grant had expired. It returned 143 before producing an immutable source cut.

I queued an explicit canonical source capture under a 1,536 MB managed capacity request (session 16499 and run `20261229T144442523Z-16868-74kvbu`). I stopped this request before host admission when both fresh native runs reported the [derived replay compile failure](xlsx-native-derived-failure-1445.md). The next capture will use a fresh capacity reservation after the live derived provider is coherent.

Latest readback at 14:46 UTC still classified host disk pressure as soft. The model-only validation and defined-name changes passed exact Rust syntax checks. No browser candidate was created, and no files were promoted to the Pages checkout.
