# Admission schema split per concern

Cause: `semio-framework-repo-limits-command` embedded the whole 156 KB admission schema (`include_str!`) to read three numbers, so its source boundary (262144 bytes) was exceeded (262904).

## Design

The one `🎟️admission/🧬️schema/🔣️.json` is split schema-first into per-concern documents next to their owning module. Every value lives in exactly one document; readers import only the concern they use. The admission index keeps `Policy` (reserve, cold model, available, growth, waits, bounds, environment names), `Messages` and every wire definition.

| Document | `$id` | Definitions moved there |
| --- | --- | --- |
| `🎟️admission/📒️learned-peaks/🧬️schema/🔣️.json` | `schema://repo.build/LearnedPeaksV1` | `LearnedPeaksPolicyV1.const` (`window`, `quantile`, `headroom`, `forecastSizeToleranceBasisPoints`, `storeDirectory`, `storeFile`, `unitHistoryReadMaximumBytes`, `unitHistoryReadMaximumLineBytes`, `unitHistoryGrowthFactor`), `ObservationV1` |
| `🎟️admission/🏔️ceiling/🧬️schema/🔣️.json` | `schema://repo.build/UnitCeilingV1` | `UnitCeilingPolicyV1.const` (was `Policy.unitCeiling`; carving rows one per line) |
| `🎟️admission/🏔️ceiling/📋️verdict/🧬️schema/🔣️.json` | `schema://repo.build/UnitCeilingVerdictV1` | `UnitCeilingVerdictV1` (TypeScript-only report shape, kept out of the Rust crate that embeds the ceiling) |

A second boundary was behind the first: `semio-framework-capacity-run-request` embeds the ceiling document and measured 278474 of 262144 bytes with the pretty-printed 112 KB ceiling. One carving row per line plus the verdict split brings the document to 88 KB.
| `🎟️admission/🛠️post-link/🧬️schema/🔣️.json` | `schema://repo.build/PostLinkV1` | `PostLinkPolicyV1.const` (was `Policy.postLink`) |

Text of the moved blocks was moved verbatim (`split-admission-schema.py` asserts JSON equality of every moved block and of everything left behind).

## Protocol digest

`package.metadata.semio.admission.protocol` hashes the canonical form of the `WireProtocolV1` definitions (`Path`, `AdmitRequestV1`, ... `HeadroomV1`) via `admissionProtocolDigestV1`. None of them moved, so the digest is unchanged: `6f8f88204fd032314ee46b31ca148b045326b1bcfd3d75cdd7c98f71924e5eb4` (verified before and after with an independent Python re-computation).

## Readers

- TypeScript: `ADMISSION_POLICY_V1` composes `Policy.const`, `LEARNED_PEAKS_POLICY_V1` and `UNIT_CEILING_POLICY_V1`; `admitObservationV1` (learned-peaks module) validates ledger rows; ceiling and post-link modules import their own documents.
- Rust: `🏔️ceiling/🦀️.rs` and `history.rs` embed ceiling, learned-peaks and post-link documents; `registry_matches(ceiling, learned_peaks)` compares the `definitions` of the two checked-out documents with the embedded ones; `compiler_telemetry.rs` reads both. The limits crate embeds only the learned-peaks document.
- Tests and oracles: Python oracles take the concern files as arguments; broker test merges `Policy.const` and `LearnedPeaksPolicyV1.const` for the native-subset equality law.
- Indexes: schema-document-index shard of `process`, warden `Sources` list, bazel scope traces.
