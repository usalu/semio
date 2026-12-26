# 🐣️ Staged births: review, scan and law (raster-colour, 2026-12-24)

## Review of `staged-birth-missing-fields-on-l2n.patch`
No fault found by reading (indices in both owners, types, the quoting callers, no hard-coded old counts in tests). It was already applied in `l2n`.

## Law: `every-field-born-law-on-l2n.patch` (sha256 starts `e9a9eac6`, next build)
`🌱️value/🧬️retained-clone/📦️original-slot/🏗️initialization/🧪️tests/every-field-born.test.ts` + `.json`. It reads the Rust sources, finds every `impl` with a raw-pointer birth or a birth macro, and fails for each declared field that birth never writes. Births written by another type are listed in the data file, as are two deliberately uninitialised fields; `mustCover` fails if a known owner stops being found.

Run under plain `node` (test wrapper removed; **the `bun` file itself was not run**): `l2n` — nothing missing; `p6/app` (before the fix) — exactly `TimeTravelLedger.unfunded_turns`, `ToolOperations.held_view_lanes`, `ToolOperations.held_view_lane_ticket`.

This is a source law, not the 0xA5 fill-and-drop run suggested: it needs no owner construction and covers new owners by itself. It cannot see a field that is written on only some paths, or a birth that uses neither `addr_of` nor the two macros.

## The other scan hits
No further gap in `🧰️framework` and the raster plugin. `OriginalArtifactPairBirth` (writes another type) and `RetainedPayloadBuilder.original` (`MaybeUninit`) are unrelated, as suspected.

## Non-zero memory: `poisoned-birth-law-on-l2n.patch` (sha256 starts `2108ff65`, next build)
The shared test allocator gets `poison_allocations_on_this_thread(pattern, …)` (with its own law). `a_native_instance_born_over_poisoned_memory_closes_and_drops` runs the existing staged-factory acceptance (`semio-plugin-native-identity-tests`) with every fresh allocation filled with `0xA5`, so all staged owners are born, used, closed and dropped over it. It adds one dev-dependency (`Cargo.lock` not touched). **Parses; not compiled, not run.**
A skipped field that owns memory fails on drop; a skipped plain number (like `unfunded_turns`) does not — the source law covers that one.
