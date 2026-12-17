# Acceptance Input Custody Audit

The repository ignore rules exclude directories named `generated`, `reports`, and `🗑️generated`, while ticket Markdown plans receive an explicit exception. Ticket-root acceptance scripts and manifests should therefore be kept as authored inputs outside those output directories, with stable names that avoid generic ignore patterns. The live replica is not a substitute for an independent durable copy: shared deletions propagate. No supported independent retention mechanism was verified in this bounded audit.

A source cut is a separate captured image, not proof that every ticket file is included. `GRAPH-SOURCE-CUT-MISMATCH.md` records that the source loader serves an authenticated captured image map. Verify membership and content hashes of each required input in a newly captured cut before relying on it; a displayed live path alone is insufficient.

A long-term fix should define a small explicit authored-input manifest with paths and hashes, store those inputs in a source-owned location outside generated/report directories, include them in the capture contract, and fail capture or acceptance when any declared input is missing or differs. Keep generated outputs under `🗑️generated`, and test capture membership and restoration independently. This is a proposed design, not an existing retention guarantee.
