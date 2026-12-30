# Committed transition replay compile repair

The Building release build reported Rust E0106 in the shared store replay candidate. The candidate must survive across separately authenticated turns, while the named comparator retains references to two envelopes. The existing scoped comparator stores fixed positions and takes both current envelopes during each call. The candidate now uses it, preserving source identity, admission pointer, row pointer, ledger issuance, revision, authority, uniqueness checking and paid closure. Admission still quotes the larger transient comparator that executes inside the scoped comparison.

Only `🏪️store/⚙️engine/🔭️derived-replay/🔏️replay-probe/transition-candidate.rs` changed in production. Its final SHA-256 is `57c8100586e1e67bc14120e0930287b4b5734ff83fe3125f1ab136dface93bcc`. The current Cargo causal package explicitly reexports the scoped comparator. The earlier immutable consumer still contained the pre-fix declaration. The frozen cut was not edited.

The repaired file parsed in `20261229T182156992Z-11032-16s1m8`. Existing native coverage includes `complete_row_comparison_obeys_fixture_and_sha_oracle` in the causal comparator and `transition_replay_candidate_proves_only_a_unique_exact_undo_or_redo_row` in store test bin 03. No Cargo test or build was launched for this repair while the release lane was held. Fresh native compilation remains for release qualification.

## Registered build facade follow-up

Locked cut `afee97c83f08` reached the store compiler after 499 host artifacts, then failed E0433/E0425 for the comparator. The earlier edit was valid against the standalone causal package but missed the explicit intermediary facade export. Store derived depends on `semio-os-spr`, which publicly exports `protocol::causal`. Its workspace dependency `semio-framework-replication` declares library name `protocol` and directly depends on the causal Cargo package. That leaf already exports both comparators. The facade now also exports `ScopedTransitionRowComparison` in its existing `causal` module.

Only `🧰️framework/🔨️modules/📡️replication/📦️packages/🦀️rust/🦀️.rs:68` changed in this follow-up, SHA-256 `86a5d28e6aa1dc6290f11dd33723002b095b5b702ffeaccaf95d55e31003ae9c`. Read-only manifest trace and Rust syntax checks passed for the exact facade chain in `20261229T185818036Z-12457-tl4v2k`, `20261229T185839005Z-17797-0wf89e` and `20261229T185839094Z-17796-9rjjqi`. No dependency or lock changes, no frozen cut edits and no compiler launch. The fresh cut still needs native qualification.
