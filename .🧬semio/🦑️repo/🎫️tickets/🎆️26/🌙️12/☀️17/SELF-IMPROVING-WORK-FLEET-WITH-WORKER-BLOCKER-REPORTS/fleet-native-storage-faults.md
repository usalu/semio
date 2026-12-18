# Fleet native storage faults, grouped by root cause

Storage root: `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/` (`S` below).

## Group 1: a receiver member vanished (g1-m12-8, g1-m12-10; reference 86fe1eff)
- Cause: `inspectPersistentReceiver` (`S/🧹️cleanup/🎛️command/🟦️.ts`) checked that `fixed.dmg` or `image.json` exists, then read receipt, backing and mount point unguarded. A sibling retirement, or one that stopped between backing and receipt, leaves one member missing, so a raw ENOENT from `lstat .cache/b/o/image.json` failed the build on every attempt.
- Fix: new `observeNativeReceiverPairV1` reads the four members together. ENOENT counts as `vanished`, so the receiver is `absent` and the strict opener births it anew. Every other fault still propagates.
- Test: `S/🧹️cleanup/🎛️command/🧪️tests/vanished-receipt.test.ts` with `vanished-receipt.json` (6 layouts, SQLite oracle, plus a propagation case). 2 pass.

## Group 2: published receipt without backing blocks forever (g1-m08-14, g1-m18-14, g1-m11-1)
- Cause: a partition left with `image.json` but neither `fixed.dir` nor `fixed.dmg` was refused by two guards that ran before any birth: the Rust ingress `blocks_opening` ("published leases partition is missing its directory backing") and the TS verdict `decideNativeFixedPartitionV1` (`refuse-protected`). Nothing could heal it, and the fixture names already said "Is Reborn".
- Earlier fixes already in the tree:
  - g1-m18-14: `imagelessMountSettledV1` in `🏠️machine-state`.
  - g1-m11-1: placeholder-loss rebirth.
  - Their tests pass: `bare-mount`, `recovered-placeholder`.
- Fix in this change:
  - TS verdict: a receipt with a missing backing is `rebirth` unless another declared backing exists, the receipt is no file, the anchor is no file beside a receipt, or a foreign volume is mounted at the root. Those cases are still `refuse-protected`, now with a bilingual, actionable refusal (`storage.published-fixed-backing-requires-its-original-backend`).
  - Rust ingress (`🩺️doctor/🔎️probes/💾️storage/🦀️.rs`, `identity.rs`): blocks only when a mount of another volume still holds the data root. The `BackingUnavailable` text (en/de, `🧬️schema/📥️dependencies.json`) now says so.
- Tests:
  - `S/🧱️fixed/🧪️tests/🩺️self-heal/` (fixture and oracle updated, 2 cases added) passes; `🌱️birth` and `🩹️torn` pass.
  - Rust fixtures `🔣️binding.json` and `🔣️facts.json` (`mountCases`) and the test `names_a_data_root_on_another_volume_as_a_surviving_mount` are written but NOT run: `repo test-rust` fails here with "Cargo.lock cannot be refreshed: crate serde_json cannot be resolved" (host registry or offline fault).

## Group 3: Immutable Store input identity changed (g1-m11-56, reference 350ba7c3)
- The cause (file stamps compared including mode and ctime after a seal) was already fixed in `javascriptDependencyAnchorKeptV1`. The worker ran an older sealed snapshot: its stack lines do not exist in the current files.
- Added here: the refusal now names the path, the expected stamp and the actual stamp (or `absent`) instead of a bare sentence. No new test (the mock-based work test does not assert this message).

## Group 4: Ambiguous Native storage backing (g1-m17, reference 4c3523f8)
- Already fixed in `🔌️backends/🧭️selection/🟦️.ts` (several anchors resolve to the selected backend or by policy). `anchored.test.ts` and `observed.test.ts` pass. m17 still runs an older sealed snapshot ("Promoting the live tree to a sealed snapshot" in progress). No source change needed; it heals with the promotion.

## Limits
- Worker states cannot be verified from here (only the local store is readable). Fixes reach workers with the next sealed promotion.
- `repo typecheck` was not run.
- Not touched: `🧪️test/💾️storage`, `📁️directory/📏️usage`.

## Files
- `S/🧹️cleanup/🎛️command/🟦️.ts`, `🧪️tests/vanished-receipt.test.ts`, `🧪️tests/vanished-receipt.json`
- `S/🧱️fixed/🌱️birth/🟦️.ts`, `S/🧱️fixed/🧪️tests/🩺️self-heal/🟦️.ts`, `🔣️.json`
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📖️texts/🔣️.json`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🩺️doctor/🔎️probes/💾️storage/🦀️.rs`, `identity.rs`, `🧪️tests/🦀️.rs`, `🔣️binding.json`, `🔣️facts.json`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧬️schema/📥️dependencies.json`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/💾️storage/🟦️.ts`
