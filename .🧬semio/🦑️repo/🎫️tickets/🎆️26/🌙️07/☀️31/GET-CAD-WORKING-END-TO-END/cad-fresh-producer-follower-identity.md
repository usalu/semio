# Fresh CAD Producer Follower Identity

The normal fresh producer previously emitted no owner line before its Cargo child, while the existing follower required a warm-owner line. A normal `--label` invocation now emits `CAD fresh owner PID <pid>; label <label>` before spawning Cargo. The two existing warm predecessor header formats remain unchanged.

The follower accepts exactly one matching normal or known warm owner header, bound to the requested PID and, for normal mode, label. It also requires exactly one matching successful receipt line after the header, then retains all existing source-witness, exact Cargo terminal, artifact digest and owner-retirement checks. Duplicate or mixed headers, wrong owner or label, mismatched or duplicate receipts and reversed evidence are refused. The existing follower is the only downstream consumer of this early identity; the successful receipt line remains unchanged. Already-running producer and follower processes retain their earlier loaded code.

The producer and follower cases failed before the change and passed afterward: two focused producer-header tests and ten private-continuation tests. Ten schema-backed owner vectors were independently validated with Ajv and checked with SQLite. The broader resource-restart suite currently has one unrelated historical-evidence error because the retained old log’s tracked source hashes no longer match the current tree; that guard was not weakened. No Cargo or browser job was launched.


## Historical restart fixture

The historical refusal test previously recomputed today’s tracked file hashes and compared them to an old log. It failed after legitimate later edits even though its intended question was whether the retained historical typed refusal matched its original evidence. The test now uses a schema-backed ticket witness containing the original snapshot, exact log SHA-256 and recorded tracked hashes; SQLite independently checks the returned snapshot and log identity. Ajv validated the witness, and the complete resource-restart suite passed all five tests. The separate changed-source refusal vector and production live-source drift checks remain unchanged. No historical log or runtime was modified.
