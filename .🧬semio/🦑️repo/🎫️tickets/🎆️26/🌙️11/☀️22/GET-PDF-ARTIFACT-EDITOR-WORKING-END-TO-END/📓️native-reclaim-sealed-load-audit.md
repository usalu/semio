# Native Reclaim Sealed Load Audit

At inspection, current door a3e2b3775e1c (51,488,824 bytes) and task b55f3a2eafbf (51,959,433 bytes) each drift only in the same reset/🧰️maintenance/🟦️.ts. Every retained receipt in both entry stores was checked against the SHA-256 of that live file; none contains its current bytes. The old door and newly captured task would disagree on a shared file, so the authenticated partition coherence check rejects that pair.

The current candidate protocol stores a complete JSON snapshot per changed entry, not an incremental overlay. It can reuse an existing same-entry candidate only when its digest, receipt, loader and snapshot validate. The two current pointer sizes total 103,448,257 bytes; this approximates new payload size, not a reservation or peak bound. At 166 MiB free, the difference is about 67 MiB before receipts, loader changes, filesystem effects and concurrent writers.

Candidate canary and self-check load JSON via fd 3; they do not require another full disk snapshot copy. Atomic publication writes one temporary snapshot and renames it. Loader text is a separate content-addressed file reused when its hash matches. The existing scoped verified orchestrator requires both coherent entries and has no supported overlay or authenticated live-code execution path.

No promotion or native reclaim was invoked for this audit.
