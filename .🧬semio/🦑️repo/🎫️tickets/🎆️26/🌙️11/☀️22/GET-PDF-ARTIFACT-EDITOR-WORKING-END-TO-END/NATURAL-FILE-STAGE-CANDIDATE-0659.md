# Natural-file progress stage contract candidate

The current natural-file job already owns the coarse import phase and its monotonic counters. Its mounted consumer discards private checkpoint state. The candidate defines an explicit version and stable enum for Read, Decode, Encode, Adopt and Publish, with independent source-byte and work-unit counters. The browser-facing schema uses canonical unsigned decimal strings so a JavaScript consumer can carry exact values without floating-point coercion. Work units cannot be relabeled as bytes or percentages.

The detached Rust model checks a fixed-size 18-byte payload. It admits a stage transition only for the same actor, instance, operation, generation and declared natural-file route. A phase change may publish without a work increase. Regressions, stale or foreign receipts, malformed versions and unknown phases never overwrite the prior observation. An independent Ajv and BigInt reference matched 23 sample observations (`20261228T065931598Z-72543-07e1u5`).

The model receives caller-supplied identity for testability. It does not authenticate identity, change the existing 17-byte checkpoint, or speak for the real actor or browser. The mounted owner must obtain the tuple from its actual active operation, use a typed declared checkpoint, and publish localized labels through the existing app progress surface, retaining the current cancellation and work accounting. The producer's stable stage for an individual PDF subphase remains a separate extension. No product file or load path changed.

[Schema](natural-file-stage-schema.json), [neutral cases](natural-file-stage-cases.json), [executable comparison](natural-file-stage-check.cjs), [existing owner trace](NATURAL-IMPORT-CHECKPOINT-UI-0700.md).
