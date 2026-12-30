# NodeGraph borrowed cursor half-cut

Direct receipt `20261228T114903711Z-54147-ri4gfc` failed on the missing `📽️source-turn.rs` under `🎒️pack/🌱️value/🛫️encode/🫳️borrowed/⏳️cursor`. Current live parent also declares `📥️body.rs`, likewise absent throughout the live pack subtree at 12:12:27 UTC. The parent was updated at 12:10:40 UTC. The frozen `a94e830d989f` parent has neither new module declaration; its 94,635 bytes differ from the live 99,496 bytes. The neighboring document cursor is also different (42,915 frozen versus 43,465 live), consistent with an incomplete concurrent refactor.

No recovery, substitution, revert, or compiler run was attempted. Wait for the author to complete the source pair, or use an authenticated coherent earlier source lane if the owning orchestration supports one. The observed half-cut does not establish that the newer cursor is otherwise compile-ready.

## Source-funded refactor audit

At 12:15:32 UTC both modules were still absent. The changed parent calls `prepare_discovery` and `prepare_expression` at lines 470 and 527, and receives `PreparedDiscovery` and `PreparedExpression` in `discover` and `expression_turn` at lines 410 and 864. None of those types or preparation functions exists elsewhere in the live Pack subtree. The frozen implementation instead accessed `FieldProjectionSource` directly in those operations. The new path explicitly passes `RetainedAllocationEffect` into preparation and charges original work, so it requires authored custody semantics rather than moving an existing body.

The parent retains `body` at line 636 but routes `Phase::Body` through absent `body_funded` at line 532, also passing the effect and bounded grant. Existing test owners include `⏳️cursor/🧪️tests/🦀️.rs`, `🧭️projection.rs`, `funded-hash.json` and the neutral branch, expression and paged-UTF8 fixtures. No code was reconstructed and no compilation was attempted.

## Arrived source preflight

Both source-turn and funded-body modules subsequently appeared. Their prepared discovery/expression types and source-work methods are exposed `pub(super)` to the parent; the Body adapter supplies the required `FieldProjectionSource::projection_view` and ranked key view, and the parent references the matching method signatures. A bounded source review found no definite missing identifier or visibility mismatch. This is not a Rust type-check or execution.

The existing independent arithmetic expression fixture passed via Bun/mathjs (receipt `20261228T125220114Z-37566-ai88sw`, 15 assertions); the independent Map/Statements/Wire byte fixture passed (receipt `20261228T125225384Z-37748-bpsind`, 3 assertions). These validate the neutral expected data, not the new Rust implementation. No producer or source edit was made.
