# Retained Source Boundary

Correction: the earlier inventory mixed live source sizes with a snapshot-owned span module and was not a valid source closure. The compiler source admission calls `readRustSourceClosureV1`, charges the actual unique existing files read (including embedded inputs where applicable), and stops at the per-unit limit. It does not simply count all Cargo manifests or files in a directory.

The retained snapshot at `/Users/ueli/.l/3f08/s/process-acceptance-d1201` reproduces the failure with the actual walker and native non-test cfg. All nine are Rust source files, relative to `🧰️framework/🔨️modules/📡️replication/🎮️mutation/🧳️retained`:

| Source | Bytes |
| --- | ---: |
| `📦️packages/🦀️rust/🦀️.rs` | 1,981 |
| `🦀️.rs` | 46,097 |
| `✂️span/🦀️.rs` | 6,351 |
| `🩹️patch/🦀️.rs` | 23,720 |
| `🩹️patch/🚚️apply/🦀️.rs` | 18,153 |
| `⚠️diagnostic/🦀️.rs` | 34,220 |
| `🎛️set-field/🦀️.rs` | 52,000 |
| `🔺️diff/🦀️.rs` | 40,409 |
| `🔺️diff/🪢️sequence/🦀️.rs` | 39,571 |
| Total | 262,502 |

The live checkout no longer includes span in the retained crate: it is a separate declared crate dependency. The same walker finds eight files totalling 253,884 bytes (8,260 below 262,144): the same table except no span, root 46,110 and diff 38,129 bytes. This is a point-in-time native non-test measurement, not a successful cargo admission or compile. A fresh snapshot must capture the current source ownership consistently; do not modify the held snapshot or relax the cap. No further source repair was needed for this live non-test closure.

For clarity, asking the walker for the monolithic library with `cfg(test)` yields 350,913 bytes in 17 files, including test support and an embedded fixture. This separate test configuration is not a measurement of the failed non-test unit, and its actual build graph and test target ownership require independent validation. The retained reproducer `retained-source-closure.ts` calls the same source walker and accepts an optional root.
