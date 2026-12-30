# Glazed atomic move implementation boundary

The active producer has one source handoff: RowSourcePreparation prepares and admits a replacement row, while RowTail immediately consumes it through RowBranchPreparation. RowListPreparation returns an owned root after one splice. CascadeFilter privately re-admits each root, retires the previous source, and exchanges the final authority, but is private to the lifecycle crate and only removes rows. A reusable replacement carry must retain its admitted row sources and each pending admission through cancellation and support extracting the final owned root; exposing the existing filter does not provide that.

The native surface operation validates finite points only, while its cold reference checks hosted apertures. The retained aperture validator tests against the current host plane. Therefore separate leaf operations cannot provide both valid endpoints and valid inverse replay for a perpendicular move. A compound operation must validate the candidate host and all authored hosted apertures, preserve independent scalar edits, stage both lists into one geometry branch, and capture the exact old rings in one inverse.

At the capacity sample, repo reported 4,527 MiB available, a 2,457 MiB floor, -1,971 MiB admitted headroom, 14 active grants and 6 waiting requests. No native test was started in this investigation. No production code was changed. The existing independent Three.js/Ajv fixture checks planes and preimage shape but does not execute retained custody, containment, inverse replay, or cancellation.

A managed `repo test-file` request for `compound-glazed-oracle.test.ts` did not complete after approximately 50 seconds and was cancelled; no new result was produced. Blocker g1-m15-635 records the missing compound lifecycle.
