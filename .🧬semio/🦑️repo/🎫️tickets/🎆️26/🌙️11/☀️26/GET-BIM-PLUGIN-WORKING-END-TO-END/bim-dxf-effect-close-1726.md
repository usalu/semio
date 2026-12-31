# Inflater close effect experiment

The release fallback remains 1712. This experiment is isolated and does not provide a production retirement cursor.

Run 20261230T172613318Z-95856-kqcd8n passed the language-neutral DXF fixture and Node zlib comparator, compressed-prefix and cancellation-cut checks, and an additional retained close test. The additional test executes the pinned actual inflater close state machine and the exact extracted RetainedAllocationEffect extent, funds and performed methods. A small test sink and matching grant structures stand in for the remaining framework contract; this does not establish integration with the full framework receipt, document owner or native job.

For each of the three close phases the experimental adapter checks the next demand and one unit of work, records the receipt, then mutates the inflater. Zero work and a release grant one byte too small produce no mutation; a rejected work receipt also leaves the 32 KiB history owned; a later accepted action releases it and records the release. All successful actions contribute one work unit. The test only covers this one-action protocol, not cancellation of the encompassing output or compressed input.

The existing PNG adapter calls the inflater close before recording performed work. A receipt failure after physical release therefore needs careful handling; it must not be copied as proof of refusal atomicity. The tested pre-receipt ordering remains a candidate pending verification against the full original-effect invocation and recovery rules.

The current SheetVectors synchronous, error and cancellation owners do not all route through a document-owned controlled retirement path. Mounting still requires every owner to preserve and close the retained inflater and paged output, effect propagation through sheet export, and actual full-framework receipt and cancellation tests. No production source, release assembly or candidate was changed.

Proof: bim-dxf-effect-close-proof.mjs, SHA-256 6cdc886c582bf6e5299d4a4eb1f27aa711a8a9d8eefb3e1370eb95b8a0bc0be0. It pins the extracted effect source at 17744679c19f28ec9b5da4fa3e44a02fe391ad1d28eba69191b2ce2ed2f6fdac, and the bundled inflater files at the digests in the proof.
