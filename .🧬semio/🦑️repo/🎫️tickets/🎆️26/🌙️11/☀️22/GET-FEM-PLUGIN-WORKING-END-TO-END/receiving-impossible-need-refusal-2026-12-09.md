# 🚧️ Receiving: an impossible need is refused at once, 2026-12-09

Closes open item (c) of `receiving-admission-fix-2026-12-08.md`.

## Design

- `OriginalReturnBudget::total_stock()` (`📬️outcome/🪙️budget/🦀️.rs`) exposes the most the Source can ever issue again: issued stock net of spend, with every hold, claim and credit returned (same value as `raw_remaining`, named for its meaning).
- `StepContext::refuse_impossible_receiving_need(quote)` (`⏱️context/🛬️owned/🦀️.rs`) compares the quote's physical axes (items, copy, capacity, release) with `total_stock()`. Work is not compared: the adaptive path already shrinks work and reports it through `work_refusal`.
- `with_native_receiving_adaptive_work` (`⏱️context/🦀️.rs`) calls it first. A need above the total returns `ValueRefusalKind::OwnershipLimit` ("original receiving need exceeds the Source's total stock: <axis> needed N above total M"), the same kind and construction as the existing "quote exceeds what the turn ceiling can issue" refusal. A need only above the stock currently free still waits (`Ok(false)`), since returnable stock can cover it.
- No new enum variant: `ValueRefusalKind` is a plain Rust enum shared across crates, not schema-generated for this module; adding a variant would touch every exhaustive match for no gain. The check is a conservative lower bound (quote only, without setup/control overhead), so it never refuses a need that could run.

## Files

- `🧰️framework/🔨️modules/🧵️job/📬️outcome/🪙️budget/🦀️.rs` (total_stock)
- `🧰️framework/🔨️modules/🧵️job/⏱️context/🛬️owned/🦀️.rs` (refuse_impossible_receiving_need)
- `🧰️framework/🔨️modules/🧵️job/⏱️context/🦀️.rs` (call in with_native_receiving_adaptive_work)
- `🧰️framework/🔨️modules/🧵️job/⏱️context/🧪️tests/📊️native-progress/receiving-admission.rs` (new test, `construct` takes a capacity demand)

## Test

`a_need_above_the_source_total_is_refused_at_once_and_a_returnable_need_waits_then_runs`:

- (a) copy need `2^25 + 1` above the Source's `2^25`: refused with `OwnershipLimit` within the first 3 attempts (a wait would exhaust the loop and fail).
- (b) two retained outputs pin about 12.5 MiB of the 16 MiB capacity stock; a 12 MiB capacity quote (below the total, above free) waits 16 attempts with `Ok(false)`, never an error; after the payloads retire and the credits settle it is admitted.
- Note: one Budget owns one live scope slot, and idle unquoted scopes refund after each call, so returnable pinning is built from adopted credits' retirement capacity, not live scopes.

## Results

Native, `-j 4`, `C:\t\rc` (repo's own `-vV` rustc ingress refuses, so `--config build.rustc="rustc" build.rustc-wrapper="" unstable.build-dir-new-layout=false`): `cargo test -p semio-framework-job-context --features testkit`, all targets pass, `original-native-progress` 19/19 (new test included), `original-return-and-retirement-contracts` 25/25.
