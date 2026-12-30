# Checkpoint companion neutral cases

[checkpoint-companions-cases.json](checkpoint-companions-cases.json) and [checkpoint-companions-check.cjs](checkpoint-companions-check.cjs) independently model the optional checkpoint `companions` property without editing the checkpoint schema or verifier. An absent property means no companions; a present array must contain 1–128 exact `{origin,segment,bytes,sha256,disposition}` records. Segment names are canonical 12-digit `.jsonl` basenames; the corresponding sidecar name is inferred as `._` plus that basename. Items require `preserve`, a lowercase SHA-256 and 26–65,536 bytes. The semantic model additionally requires an origin in the supplied roster with a nonempty head, a segment no later than its terminal segment, unique origin/segment pairs, and no more than four MiB in total.

Run `20261227T092452739Z-7156-47z4fa` passed 18 cases and four generated budget cases with AJV and the independent Node semantic model. The cases include absent versus invalid empty array, roster and empty-head mismatches, exact and past-terminal boundaries, duplicate pairs, bad names or fields, 128/129 members and exact/over-four-MiB totals. The local AJV schema covers only the companion property; full checkpoint schema and authenticity are the production verifier's separate responsibility.

The agreed signing-material model appends rows `[origin,segment,bytes,sha256,"preserve"]` to the existing checkpoint material, sorted by ASCII origin and then segment. Absence maps to `[]` for material construction, although a present empty array is rejected before signing or acceptance. Python independently produced SHA-256 vectors for the complete canonical text; Node reproduced them and checked that reordering preserves material while changing any row field changes it. Fixture values are:

| Case | Canonical text SHA-256 |
| --- | --- |
| Two companions | `6a169431b799c1ece210174c0d70ccd78dd936fe73e193442bab301fb2f2ce7f` |
| Property absent | `d5d190e6c61fd0fde968ddc596c1170c941d39fc5ad7e39290a7c93a39a73c2c` |
| Multiple origins | `391bacb52ac5e7fcc769b224458b37a07475c2381c3e01fa73292455fe2e35f5` |

These are synthetic canonicalization vectors, not signatures or issued checkpoint receipts. This check reads no filesystem sidecar and does not prove a signed inventory matches real bytes, that the roster is authoritative, or that a writer is fenced. The earlier unextended canonical material lacks the final companion row array; any existing signatures over that representation require separate treatment. No production source, existing checkpoint files or live data were modified.
