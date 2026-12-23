# 🚫️ Oversize command wire: refusal must not kill the actor

## Cause
1. `OpBinaryProducer` (`📜️declaration/👷️job/🎮️command/🧬️op-binary`) refused an over-maximum encoding with a `ValueError` (`OwnershipLimit`).
2. The failure left the manifest dispatch, was retained as `FailedDecoded`, and after retirement `exchange_generic` (`⚛️reactor/🔄️turn/⌨️command-ingress-turn`) returned it as the turn's `Err`. Only `staging.document-revision` was answered on the command ingress.
3. A turn `Err` latches `value_fault` in the guest entry (`⚛️reactor/🎟️context/🌉️call`), which refuses every later dispatch, and crosses as `ActorCallFailure::Semantic`; the component bridge marks it terminal and the shard worker answers `actor-poll.terminal`.

The terminal poll is therefore correct for what it receives. The wrong decision is one layer down, in the guest ingress. The TypeScript side is unchanged.

The same path affected every plain fault raised during dispatch (argument bridge refusal, unknown action key, read-only viewer, document still loading, command stalled), not only the wire ceiling.

## Fix
- The producer raises a plain `Fault` `plugin.command-wire-exceeds-maximum` (message carries actual and maximum bytes).
- `scoped_command_refusal` answers a revision conflict or a plain fault (`OriginalTurnFailure::plain_refusal`, the rule reserved routes and typed publication already use) as `CommandIngressStatus::Fault`, only once the command's ingress owner is gone. Spent effects, refused receipts and other value refusals still fail the turn.
- The command turn loop stops after a command turns `FailedDecoded`. Continuing could retire it inside the same turn, bypassing the instance source drain and the scoped answer.

## Owner retirement (by reading, not executed end to end)
`drain_failed_command_sources` runs the instance maintenance ladder, which closes the typed command source (producer, command box, caller loan) while the command scope holds the terminal witness open, then releases the scope and the action ingress source.

## Not changed
`🎮️command/🎟️typed/📨️wire` has a similar `ValueError` refusal ("native command wire exceeds its declared maximum") but `ArtifactOriginalCommandWire` has no production consumer.

## Tests
- `🎮️command/🎟️typed/🏃️runtime` `owned_producer_limit_admits_large_wire_and_keeps_ordinary_limit` (fixture `limit.json`, `serde_json` as oracle).
- `⌨️command-ingress-turn` `a_settled_command_refusal_answers_only_its_own_command` (fixture `🧪️tests/🔣️.json`).

## Results (2026-12-22)
`SEMIO_UNIT_CACHE_REMOTE=off repo --language=en cargo --store=shared --configuration=prototype -- test -p semio-plugin-command -p semio-plugin-reactor-turn --lib -- owned_producer_limit a_settled_command_refusal only_a_borrowed_unspent`: exit 0, 1 + 2 tests passed.

No failing run was observed before the fix: the queued first run had not compiled when the fix landed.

Not verified: an actor receiving an oversized command and then a next one (loop stop and owner retirement are read only), the other test suites of the two crates, the wasm build, the live playground.

A fleet replica restart (15:23–15:29) reverted the edits; they were reapplied and checked before the run above.
