# Rel28 disk-owner recheck at 08:15 UTC

No new multi-gigabyte reclamation or remote compiler receipt is proved safe and available. At 08:14:43 UTC, `statfs` on the workspace filesystem reported 11,655,749,632 available bytes, approximately 2.84 GB below the 14,495,514,624-byte hard floor recorded by the current release audit. The figure is a point-in-time filesystem observation, not an admission grant.

The active compiler store is the repository's `state/3f08bbea/b/r/m/u`, not the separate short-root image previously inspected. Its four lane metadata records show:

| Lane | Last recorded crate | Recorded logical bytes | Fresh bounded observation |
| --- | --- | ---: | --- |
| p17ed1 | PDF 1.7 prototype | 17,554,061,786 | Rel28's warm lane, last used 08:02; preserve for the release. |
| p2df02 | plugin-describe | 15,893,902,257 | Two live-marker entries name a PID that exists at inspection, and a temporary directory changed at 08:12. PID existence alone does not establish process identity. |
| p46878 | replica-converge | 3,588,240,257 | Metadata had no `holdUntilMs` and its marker directory was empty. A `self-check-publication-hold-...` temporary directory exists, but its name alone does not prove a live lane hold. Cross-agent need, actual process/file custody and physical savings remain unproved. |
| p8fae1 | note component | 3,587,723,295 | Two marker entries name a PID that exists at inspection; its owner is a separate note-component session. PID existence alone does not establish process identity. |

The only specific promising **candidate**, not an authorized deletion verdict, is p46878. The existing public owner `removeIdleLaneV1` (`⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/🟦️.ts:206–209`) acquires the lane collection claim, rechecks live markers, restart hold and Cargo/open-file custody, and retains owned receipts before removal. If the replica-converge owner confirms it is not needed, the coordinator can request that exact owner under ordinary admission and measure actual host free space before and after; a logical 3.59 GB record does not establish that enough APFS blocks will be freed. This is not a recommendation to stop the other worker or delete a directory manually. The collector can decline safely. The 2048 MiB launcher-promotion wait remains unresolved and an ordinarily admitted direct owner invocation has not been demonstrated under current pressure.

A subtle inspection boundary: `readPoolV1` and `collectIdleLanesV1(...dryRun:true)` are not strictly read-only in current source. They reach `laneLiveV1` (`🧵️lane/🟦️.ts:157–162`), which can mark interrupted builds and remove stale marker files; `listLanesV1` also records lane sizes. This audit did not call them. A read-only MCP `cache_status` attempt did not finish in the bounded wait and was cancelled without a result.

The declared fleet Cargo operation remains diagnostic only: [the receipt audit](FLEET-CARGO-RECEIPT-AUDIT.md) shows that its returned artifact digest is not the native compiler capture and provenance receipt required by the PDF assembler. The explicit NFS store does not authorize local Cargo build directories. No new compatible authenticated fleet receipt, owner action, freed blocks, policy override, lane removal or compiler run was observed.
