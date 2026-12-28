# Narrow disk dry-run and custody at 10:32 UTC

The supported bounded Rust preview was `repo cache gc --area=rust --dry-run --language=en`, receipt `20261228T103220950Z-74009-czfuml`. It waited 14 seconds for its 615 MB initial reservation, then waited a further 17 seconds to grow to 2048 MB. It was cancelled by this audit at the requested roughly 30-second limit and exited 130. The collector did not produce an eligibility or freed-byte result, so no current Rust candidate can be inferred.

Read-only `repo leases status --json --language=en` succeeded. A bounded extraction in `20261228T103306269Z-77193-3yw7c3` reported 26 live protected native-image/cargo holders, including multiple shared holders of `.cache/b/p`; active component staging also held product image leases in the preceding status. These holders are not an enumeration of retired scratch. The historical zero/busy receipts in [prior audit](disk-reclaim-audit-0807.md) do not establish present eligibility.

No collector completion, eligible retired entry or reclaimable bytes were demonstrated. No removal, forced lock, image operation, source edit or build was performed.
