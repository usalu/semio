# Cargo source admission policy audit

The source read refusal reports the size of the next file and the remaining closure byte budget. It is not a per-file size limit. Admission counts the full Rust source closure per selected compiler unit.

The policy in `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🔣️policy.json` defaults to 262144 bytes, 32 files and 4000 active lines. Exact manifest, package, target and kind may select an explicit override; the effective limit is the minimum of that chosen policy and the crate boundary. Six overrides name Stdio units: xlsx calculation (589824 bytes, 72 files, 11264 lines), mutations (327680, 36, 4608), model (262144, 32, 4608), vocabulary (262144, 32, 5120), commands (294912, 32, 4096), and dwg read-records (262144, 32, 5248).

The existing `source-admission-preflight.ts` uses 256 as the default file limit, replaces rather than minimizes local limits, does not apply the unit-specific policy overrides, and uses default features and hand-authored target cfg. Consequently its results do not prove admission for actual Cargo compiler graph selections, especially for feature-unified dependencies and host build units. The preflight scans only libraries with explicit lib paths; it does not establish the binary or build-script unit closures.

No complete check of framework dependencies was possible in this audit; a native repo tool invocation waited for capacity and was canceled. The selected Cargo graph with its actual unit cfg is needed for a conclusive check.
The retained console suffix surfaced the raw read refusal and its remaining per-unit budget. The blocker report for exposing the crate-level boundary in the visible component output was refused by the shared blocker store with `corrupt event log: g1-server staged append size`. The admission implementation carries a typed aggregate breach. The full failed console output was unavailable to verify where its aggregate context was printed.
