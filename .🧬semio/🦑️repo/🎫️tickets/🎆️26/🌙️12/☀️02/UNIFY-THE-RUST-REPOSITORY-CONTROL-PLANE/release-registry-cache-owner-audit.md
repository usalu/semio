# Managed macOS Release Registry Cache Audit

The owner is the existing repo Cargo unit cache under `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache`, invoked by `🏃️process/🦀️cargo/🚪️launcher/🟦️.ts` around line 315 for a managed lane. The q2f052c recipe identifies the sealed 7665 source, release profile, and pinned macOS compiler. The q61a3db and q2f052c observed lookups prove the wrapper ran on both lanes. Cargo's `fresh:false` means Cargo invoked the wrapper; it does not prove a compiler invocation. `📜️script.ts` records `local-hit` after successful restoration and returns without compiling; a `miss` is recorded after compilation.

| Unit | Both lanes' identical first-level key prefix | 95842 q61a3db | 7665 q2f052c |
| --- | --- | --- | --- |
| proc_macro2 | fcb29207859a | local-hit | miss |
| quote | 66cd9eee2802 | local-hit | local-hit |
| serde_derive | 6e5610d8d6b0 | local-hit | miss |
| syn 2 | 8a73d600ab86 | miss | miss |
| syn 3 | 32c57b2c51c3 | local-hit | local-hit |
| unicode_ident | 323ef9bf01d7 | local-hit | local-hit |

Evidence is `.cache/b/r/m/u/y/lookups.1.jsonl` and `lookups.jsonl`, correlated by lane and crate/source/features to the six observations in [the previous comparison](release-registry-reuse-opportunity.md). All recorded component digests match for each pair. The six output matches therefore do not establish six duplicate compiles; three 7665 lookups were hits and three misses. The 95842 lookup for syn 2 and the 7665 lookup both missed on the same key. The lookup journal does not distinguish an absent, evicted, invalid, unavailable, or otherwise unusable entry. Identical keys and bytes alone do not identify which; it would be unsafe to assert a root cause or force a hit.

The existing first-level key includes toolchain identity, normalized arguments (including target, flags and features), root source digest, extern artifact digests, selected environment and output-determinism contract. The cache also validates compiler dep-info inputs and observed environment before restoration, uses immutable content-addressed outputs, and has separate build-script run caching with input checks (`🔏️key/🟦️.ts`, `📜️script.ts`, `🏗️buildscript/🟦️.ts`). Linked units and host tooling need their existing platform and toolchain safeguards. Reusing the Cargo target itself across sealed sources is not justified: [the source lineage investigation](successor-cross-target-lineage.md) demonstrated stale first-party paths.

The appropriate extension is diagnostics in this existing owner, not a second registry cache: record bounded, non-sensitive miss reason categories for absent entry, rejected dep-info/environment, missing or corrupt object, and failed restoration, including publication and retention/eviction outcomes, keyed to the existing lookup and lane. Keep misses conservative and preserve all current validation and source isolation. Once evidence identifies a demonstrated cause, improve the corresponding admission, publication or retention path without weakening the key or validation. Measure same-key hit and avoided compile time through the managed release path. No new builds or product changes were made in this audit.

The per-lane unit event journals add a cost estimate. For the later release they recorded 30.756 seconds for proc_macro2, 1.459 seconds for syn and 32.507 seconds for serde_derive, or 64.722 seconds of unit time in total. All three units published successfully afterward. The earlier syn miss also published successfully. No matching eviction entry was found in the retained eviction journal. The observations narrow the investigation to loss or rejection between publication and lookup; aggregate unit time does not establish elapsed build time saved.
