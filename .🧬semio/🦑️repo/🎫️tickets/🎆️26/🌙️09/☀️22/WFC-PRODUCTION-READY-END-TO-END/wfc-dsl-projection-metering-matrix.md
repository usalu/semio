# DSL projection metering source matrix

`🗣️dsl/🧬️schema/🪆️binding` provides the following authored quote call sites, not a proof of sufficient runtime accounting:

| Owner | Root and traversal quote as authored | Key behavior |
| --- | --- | --- |
| scalar and byte leaf | missing leaf helper on empty path; nonempty projection is invalid | key path refused |
| pair | root 1; valid child adds 1 to child quote; invalid branch refused | valid child adds 1 to child key quote |
| optional | empty and `[0]` 1; `[0,0]` adds 1 to max(absent 1, child root); deeper adds 1 to child | `[0,0,...]` adds 1 to child key quote |
| persistent sequence | calls missing sequence helpers with lookup ceiling `usize::BITS*16+1`; actual child lookup is indexed `get` | child key delegates after indexed lookup |
| ordered map | root 1; ranked lookup adds `usize::BITS*2` to child | root key quotes `usize::BITS*2`, nested adds same to child |
| receiving primary | missing ordinal helper with path length and 16 | existing test expects 16 at depth 0, 48 at depth 2 |

A key `TextReadView::from_str` borrows the original string and is not a text copy. `🫳️borrowed/🧵️cursor/tree.rs:28-35` is a prefix adapter that preserves source identity and forwards original path, quotes and effect; it does not itself produce a replacement owner. The `TextReadView` canonical type remains owned by paged text.

`🌱️value/🎟️control/🧬️contract/📦️effect/🦀️.rs:43,55` exposes remaining original work and `performed(delta)`. Its sealed work sink records delta before returning whether its ceiling was met (`.../🎟️work-action/⚙️operation/🦀️.rs:69-71`), so false is not a no-op. The expression cursor (`.../🛫️encode/🧮️expression/🦀️.rs:16`) checks remaining then accounts one performed unit before a pure transition. A maximum quote is not automatically proof of actual work performed. Admission and overflow refusal, source-access ordering, receipt settlement and no double charge require explicit owner tests.

The current blanket field projection adapter omits delegation of demand and borrowed key view. Moreover `🫳️borrowed/🧵️cursor/record.rs:69,90-99,140` contains direct unfunded projection calls; line 69 uses its own `NativeEncodeControl.commit_work(1)`. Merely restoring missing helpers cannot establish end-to-end coverage or justify charging another independent receipt on the same operation. The writer received the matrix and caveats. No source was edited and no compile was started.

## Receiving-primary follow-up

The newly authored `🛫️encode/🛬️receiving/🦀️.rs` funded methods preflight the ordinal quote and then record the entire quote via `effect.performed(work)` before calling `locate` and `view`/`key`. The fixture expects the full 16 units even for an early invariant refusal. Whether that represents an authored indivisible charge or overstates actual performed work is not established by this inspection. `locate` loops path components with no checkpoint or explicit maximum path length at this boundary. `RetainedAllocationEffect` and its work sink expose grant, remaining work and performed receipt but no cancellation checkpoint in the inspected APIs. `NativeEncodeControl::checkpoint()` can reach the original cancellation/observer (`🌱️value/🛫️encode/🦀️.rs:228`), but it is not passed into the funded projection port. The owner was notified; a caller can checkpoint between bounded calls, and no synthetic cancellation was introduced here.

## Reconciled receiving owner

The prior follow-up described an intervening peer version, not the subsequently reconciled owner. Re-reviewed source SHA-256 `8c74e288decd38de26ee5bd708bf939c5177df5cdeaa631c4d6097bb2df0a731`: the funded ports call `effect.funds` on the ordinal quote and then record individual source visits against the same effect; they no longer precharge the full quote. Root key/view each perform three validation visits and seven slot visits, and an incomplete allocation refusal stops after three; authored tests expect those totals. Inspected branches remain within the 16-per-level quote. The node graph is finite and acyclic, so a too-long invalid path reaches a terminal error rather than traversing all remaining components. The returned view borrows the original lifetime and ranked keys are static. No effect-level cancellation checkpoint was found; fixed source traversal bounds limit this particular call. This is a source review only: nested/rank cases, debt behavior, the caller integration, and compilation were not independently exercised in this audit.
