# Native editor regression static recheck

- Abort replay: `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🕰️history/🏁️replay/abort.rs:36` forwards the receiving closure’s `grant` and `work` into the replay; the scope owner obtains them through `with_native_receiving_work` in its `🦀️.rs:48–50`.
- Frames, Report, and Model config owners still declare `original_pack_value_operation_receiving!` and `store_disposer_birth` using the shared bounded helper. The window ownership law still compares all three disposer declarations.
- The one-item preparation test at `✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🦀️.rs:487` uses the real `ReplaceQc` mutation, preserves the native receiving identity, and derives its limit from the shared 32,768-turn fixture (65,536,000,000 lifetime fuel). The current receiving outcome still supplies `into_result`.
- Mesh and snapshot exporters still retain their selected construction destinations (`ConstructionSlot`, `ConstructionTarget`) and call the shared construction close. Snapshot preserves the quoted cursor unit and stashed result. The shared owner still quotes and performs interrupted retirement.
- The report export command retains the real JSON download effect and portable fixture checks; its absent-report branch is still a no-op.

No overwritten fix or definite new compile mismatch was found in the inspected paths. This is a static check only: no tests, feature resolution, compiler or end-to-end execution ran, and it cannot establish that the current live source compiles or that the older regression sweep passes.

## Native compile correction

The later live native metadata run reported missing Pack receiving and operation trait bounds in all three window config owners; the earlier static recheck was insufficient to detect these missing implementations. Frames and Report now derive bounded record receiving, provide the original snapshot record receiver, use the existing raw Pack Value operation receiving contract, and expose their authored field target. Their wire retains the original edit-message wrapper. Model is handled separately by the root worker. Source assertions passed; the coordinated native rebuild remains pending.

## Follow-up native regressions

Both checked export tests had polled after a successful explicit cancellation had already transferred the exact active owner into bounded cleanup; the host cancel command responds `Done`. Their loops now treat that acknowledgement as terminal and check a second cancellation is refused. The focused run subsequently passed both tests. The other 95 short cases passed in the preceding run.

The synthetic-orbit run remained at stage 0 while a sampled test thread repeatedly cycled the host driver. The fixture host turn had omitted the standard same-Source turn renewal; it now calls `fixture_next_host_turn`. The run loop also records cumulative original Work, retained progress and presence, and fails with diagnostics after the existing 4,096-turn idle budget. Those counters persist across the local renewal. The start action creates its run ledger entry internally and returns its status; it does not return a shell SpawnJob effect. Current orbit execution is pending, so no outcome is asserted.

The existing cancelled-interrupted-construction law was not registered in the construction test module. It is now included in the `semio-framework-job` unit tests; its fixture and referenced helpers are present, while compilation and execution remain pending.

The original orbit host fixture also omitted the reactor ownership receipt collection. Its driver now invokes the existing mounted-policy validator before maintenance, after maintenance and after publication; this releases the documented `holds_receipt` gate without discarding authority. A rerun remains necessary to establish the stage-0 cause and result.

## Typed-run host comparison

The fixture calls `advance_typed_operation_publication`, whose canonical implementation drives `InstanceExtensions::drive_turn`; a separate worker pump is not required. The framework toy driver collects ownership receipts before and after that call, consistent with the updated fixture. Start creates its run ledger entry synchronously and returns an output status rather than a shell SpawnJob effect. One remaining mismatch is the fixture's unconditional discard of local-interaction query replies: the canonical settlement helper acknowledges page replies with their exact tokens. No evidence currently shows the orbit using that path.

The synthetic-orbit source declares seven nonignored tests: asset, DSL ground truth, PNG oracle, reconstruction, abort, finalized undo, and unregistrable capture. Two more are explicitly ignored diagnostics/asset regeneration. The registered interrupted-construction cancellation law passed 1/1 in native run `20261221T022046734Z-17895-byuqn1`.

The next orbit run failed receipt validation because the fixture passed its large unbounded local stock directly into publication, whereas the ToolRun producer correctly reported that actual grant and the host validator required the mounted policy. The fixture now issues a fresh same-Source publication turn restricted to the mounted preparation grant, as the canonical registered driver does, then renews for page handling. The full receipt check is retained. A fresh exact run remains necessary.

## Bounded reconstruction Work

Stage 2 is feature matching. Source inspection found that each `engine.advance(1)` can do up to 1,024 descriptor comparisons without producing an observation, while the prior job only spent fuel on visible decisions. It also left replayed silent units uncharged. This defect is independent of the sampled host-stage-2 stall, whose stack had no engine frames.

The schema now defines one Work unit per bounded advance. The job charges before every actual advance, including silent and replay work, while decision counts and checkpoint/trace semantics remain based on evidence. A language-neutral one-unit empty-ingest case verifies that silent work cannot also advance the engine; the existing single-fuel versus whole-run trace/output comparison remains an oracle. JSON parsing and static charge checks passed. Native compilation and execution await the coordinated lane.

## Source succession boundary

The stage-2 diagnostic reported 63,939 copy bytes of the original 528,482,304-byte fixture stock at pair 129/374. `fixture_next_host_turn` renews a turn only within the original total; it does not mint a successor.

The production browser actor checks succession at the exclusive host-call boundary when original stock falls below one quarter or the starvation threshold is reached. It requires no outstanding Source call, held output, or externally running job; the kernel issues a successor and the component admits it under the predecessor, with the paid receipt validated. Source operation, generation, clock and deadline remain unchanged. The native actor succession law independently exercises a running registered job and refuses succession while an output is held. The actor stock policy sets low-water divisor 4, floor divisor 16 and starvation window 8.

The existing fixture helper `fixture_succeed_event_stock` validates the previous issued event and invokes the original return budget's `succeed`, which carries live holds and checks they fit the successor. `next_archive_host_event` first settles the receiving scope and validates its armed lifetime; it uses that helper if the budget is bound, otherwise issues a fresh event. This testkit helper models Source stock succession but does not exercise the kernel/actor protocol itself. A faithful long-running host fixture must invoke it only at a settled external host boundary, after exact presented outputs and receipts are handled, under a fixed authored successor policy; it must retain refusal and accounting, rather than refill each internal job step or enlarge caps.
