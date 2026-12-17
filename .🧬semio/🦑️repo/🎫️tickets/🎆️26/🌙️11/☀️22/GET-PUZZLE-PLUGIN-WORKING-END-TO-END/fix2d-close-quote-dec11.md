# 2D typed-json close quote above one 4096-byte turn (Dec 11)

## Cause
`json_oracle::retire` admits `Arc<T>` as `RetainedCloneSource<T, ArcLease<T>>`; the shared check `drain` (source-custody) asserts copy+capacity+release <= 4096 per quote. The quote (copy 16, release 4787-4790, depth 1) is the compact close's cold quote (`🔗️source/🧯️compact-close`: copy = size_of Option<Box<dyn ..>> = 16, release = payload shell + cold bytes). The source half of the payload is `ControlledRetirement<SealedShared<T>>`. `SealedShared<T>` implements `RetireOwned` without `T: RetireOwned`, so it never forwarded `T`'s `cold_ceiling`: its quote was only filtered by the global 65536 ceiling and its `retirement_cold_ceiling()` was the default 65536. The earlier agent's `ArcLease`/`Vec`/`Option`/`Box` delegation never ran on this path (`ArcLease` is only the authority half), which is why results were identical before and after. 3D and 5D pass because their snapshot is smaller than 4096 cold bytes.
Not a single indivisible allocation: the quote is the whole snapshot tree released cold in one turn; once refused, the staged cursor closes it in small turns.

## Fix (framework, root)
- `♻️retirement/🦀️.rs`: new instance method `RetireOwned::retirement_cold_limit(&self)` (default `retirement_cold_ceiling()`); `Deferred::cold` filters by `min(global, limit)`.
- `♻️retirement/🔗️arc-custody/🔒️sealed/🦀️.rs`: `SharedIssuer` carries `cold_ceiling` (`T::retirement_cold_ceiling`); `SealedShared::retirement_cold_bytes` (shell included) is filtered by it and `retirement_cold_limit` returns it.
- `♻️retirement/🎮️controlled/🦀️.rs`: `cold_close_quote`, `cold_close_ceiling` and `OriginalSlot::cold_bytes` honor the owner's own limit instead of only the global ceiling (the compact close and `ControlledRetirement::next_demand` consult them).
- Earlier agent's `ArcLease`/`Vec`/`VecDeque`/`Option`/`Box` delegation and `Puzzle2dMutation` `cold_ceiling` are kept: they make `Vec<Puzzle2dMutation>` and wrappers carry the element ceiling through the same filters (needed by the paths above).

## Results
NOT YET VERIFIED: the verification run `🗑️generated/q2d-1.log` (typed-json, 4000 MB) sat in the capacity queue for over 85 minutes (host memory saturated by other agents; it ends with `attempt 1 exit <code>` and a `test result` line) and compiles the sources when it is granted, so it picks up the edits above. The cause was derived statically from the code (compact close quote shape copy 16 = Option<Box<dyn>>), the instrumented type-name probe was removed again before the run. Framework retirement tests were not run (same queue).

## Touched files
- 🧰️framework/🔨️modules/🌱️value/♻️retirement/🦀️.rs
- 🧰️framework/🔨️modules/🌱️value/♻️retirement/🎮️controlled/🦀️.rs
- 🧰️framework/🔨️modules/🌱️value/♻️retirement/🔗️arc-custody/🔒️sealed/🦀️.rs
- (kept from earlier) ♻️retirement/🔗️arc-custody/🦀️.rs, ♻️retirement/📋️collection/🦀️.rs, 2d mutations 🦀️.rs
- 2d mutations typed-json oracle: temporary eprintln added and removed again (no net change)
