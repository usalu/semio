# Component growth deadlock: an unattainable ask waited for for ever

## Symptom

`repo ./📜️script.ts dev playground sourcing react prototype --source-cut` sat for more than 8 minutes in the component build: 0 units compiled, 0 running, 0/4 components staged, CPU idle, 23 fleet slots unused. The log (`🗑️generated/cuti-1.log`) repeated `[capacity] waiting ... for cargo-growth: not enough free memory (need 5798 MB; 498 MB spare ...)`.

## Cause

1. `ParentComponentMemoryV1` (component pass, `🧵️job-slots/🟦️.ts`) asked the machine gate for the whole shortfall of one component, `baseline + peak - allowance` (5798 MB), as a single `cargo-growth` request.
2. Its only bound was `ceilingMegabytes`, a static figure from the physical memory minus the floor (about 12.7 GB on this 16 GB host). Observed memory never entered: with about 7.3 GB available, at most about 4 GB could ever be granted above the floor, even if every other grant ended.
3. The grant did not even carry the controller (`carriesNothing`), so the pass kept polling "for a wider grant" for ever (`carriesNothing && waitedOut`), and the fleet branch was skipped because a fleet job needs its 512 MB footprint inside the grant, which the grant did not hold. The three local slots and the 23 fleet slots therefore never started anything.

## Fix (one general mechanism)

- Law of grant growth, `decideGrantGrowthV1` (`🎟️admission/🏔️ceiling/🟦️.ts`) and its Rust twin (`🛤️native/🌱️growth/🦀️.rs`, `decide`): a new input `stepMegabytes` and a new verdict `step`. An ask above the free memory beside the floor and reserve is shrunk to its minimal step instead of waited for whole. A step that is itself above the observed free memory beside the floor stays `wait` (it cannot be served now). Without a step the law is unchanged.
- `ParentComponentMemoryV1.acquire` asks only the minimal step: the shortfall that lets the grant carry one fleet footprint beside the controller. It never asks above the host's observed room, grows again only while the grant cannot carry a step, and otherwise returns without waiting so the pass starts work with what it holds (fleet first when reachable, local alone otherwise).
- A step the host can never give is refused at once (no queueing) with `ParentComponentGrowthUnattainableErrorV1`, bilingual (en / de), unless the fleet is merely busy. Both languages also announce the shrink on the log (`describeParentGrowthV1`).
- The component pass wires the observed host through the existing growth port (`grantGrowthPortV1().local()`), the step from `componentFleetChargeV1.footprintMegabytes`, and the build log.

## Files

- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🏔️ceiling/🟦️.ts`
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🧵️job-slots/🟦️.ts`
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🧵️job-slots/🧬️schema/🔣️.json`
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🌱️growth/🦀️.rs` (+ `🧪️tests/🦀️.rs`)
- Tests: `🎟️admission/🧪️tests/📈️growth/` (`🔣️.json` corpus with 4 new cases, `🐍️.py` oracle, schema, `🟦️.ts`) and the new `🧩️component-pass/🧵️job-slots/🧪️tests/🪜️incremental-growth/` (`🔣️.json`, `🟦️.ts`).

## Tests

- Language-agnostic corpus `📈️growth/🔣️.json`: unattainable ask shrinks to `step`, ask within the room still `grow`s whole, step above the free memory `wait`s, no step keeps the old `wait`. The TypeScript law, the Rust twin and the independent Python oracle must agree.
- `🪜️incremental-growth/🔣️.json`: the 5798 MB ask on the 16 GB host asks 444 MB, starts on the fleet; without a fleet falls back to local; a grant that carries nothing grows by the minimal step only; an ask within the room is granted whole; an unattainable step is refused at once with the bilingual message.

## Verification status

Run directly with the pinned bun on the live tree (promotion of the live tree was blocked by concurrent launcher edits elsewhere: the moved `🚪️launcher/🧬️schema`, then an invalid-repository-cargo-launch policy error):

- `🪜️incremental-growth` (new, 6 tests), the job-slot `🌱️growth` and `🎟️parent` suites: all pass.
- `🎟️admission/🧪️tests/📈️growth`: the growth-law corpus test (TypeScript law against the Python oracle, including the 4 new cases) passes; 16 of 17 pass. The one failure, "a partly paid native growth is counted exactly and is not released before compiler settlement", is a broker test of `🎟️admission/🟦️.ts`, which other agents are rewriting concurrently (about 100 changed lines); it does not touch `stepMegabytes` and fails identically on a snapshot run through `repo test-file`.
- Rust twin (`semio-framework-repo-cargo-growth` law and oracle tests): updated in step with the corpus but not run, because the Cargo tests cannot start while the live tree is blocked (direct cargo is refused by policy).
