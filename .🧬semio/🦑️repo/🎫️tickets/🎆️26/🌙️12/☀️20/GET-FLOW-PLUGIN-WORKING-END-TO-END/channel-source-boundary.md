# Channel source boundary

The observed captured unit exceeded the 4,000 active-line boundary. The owner `🚧️limits/🦀️crates/🟦️.ts:111–127` asks the compiler admission source-closure reader for each target and configuration, sums active lines in that closure, and reports the maximum. The live tree measured 3,970 before this change.

Moved the archive child and window wire records plus archive member sizing and field-extraction functions, with their bodies unchanged, into `📡️spr/🧵️channel/📦️archive/📋️wire-values/🦀️.rs`, under the already-dependent archive crate. The channel continues to reexport the same types and its codec uses the archive-owned functions. No Cargo dependency, manifest or lock changed.

The actual repository `limitsReadCrateV1` and `limitsMeasureCrateV1` checks in run `20261229T135615923Z-43520-y0iggz` measure channel 3,883 active lines (117 below the limit) and archive 1,179; both also satisfy the physical source file and byte limits. This is a source-boundary check, not a compilation or runtime test. No native compiler was launched.
