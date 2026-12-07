# Constrained import: the "last page" is accepted; the decode is unaffordable

## Page 51 is not the problem
- The probe offers page 51 (attempt 50). The guest consumes it: its status is `command-pending` with `pageIndex 51 == pageCount` (the advanced terminal cursor), not `page-accepted`, because `continue_generic_assembly` runs `exchange_generic` right after the last page and that overwrites the status. The probe only counted `page-accepted`, so it printed "50/51" and `waiting` stayed true. This is a diagnostic miscount, not a missing page. Fixed in `guest-editor-probe.ts` (the last page counts as accepted when the pending cursor reaches `pageCount`); also added `pollMs`/`effects`/`frames`/`nextWake` to the receipt diagnostic.
- Renderer variants show the same status on page 51 and complete 8 polls later.

## Real cause (guest capacity, not pacing)
- Same attempt 50, constrained: one step copies 24,023 items (work 231,971), then the remaining tenure stock is ~29,000 items. Every later poll pays work 10 with zero copies, zero bytes and zero frames (0.4 ms per poll): the decode cannot afford its next step and soft-refuses forever, paying 10 fuel so the stall detector (zero-cost only) never trips. ~8,600 polls later close fails with `work-limit`.
- Renderer variant: the same turn copies 613,317 items and finishes the import in 8 more polls. The constrained scenarios use the law's `operationSource` grant (64,000 items per tenure, stock about 53k when the page arrives).
- Control: the same scenario with `--material-sized-stock` (1,600,000 items, `guest-material-stock-law.json`) passes (exit 0, 1363 receipts, add-node and history round trip).
- So the import step needs ~600k copied items atomically; the constrained 64k stock can never pay it. Only page-streamed decode (apply and release per page, see claude-constrained-worklimit-dec06.md) makes it fit.

## Guest defects (not fixed, need a rebuild)
1. A decode step whose demand exceeds the remaining stock pays 10 work per poll and refuses forever instead of faulting (`plugin.command-capacity`-style typed fault) or retiring the command.
2. No page-streamed command decode.
No native test written: no streaming API exists yet to exercise; a refusal test needs the exchange crate harness.

## Scenario status
`editor-2d-de-constrained-{inline,file-picker}` cannot pass with the 64k grant until (1) faults cleanly and (2) lands; with the material-sized stock they pass. Decision for the caller: either run these two scenarios with `--material-sized-stock` (probe flag, 1.6M items) or implement streamed decode.

## Landed (third pass): typed capacity fault (defect 1)
- `StepContext::admit_supply(demand)` (`framework/🔨️modules/🧵️job/⏱️context/🦀️.rs`): refuses typed (`ValueRefusalKind::OwnershipLimit`, "step demand exceeds what the finite stock can ever supply") when the demand does not fit the Source's whole remaining stock (`original_source_total_grant`, never the narrow turn alone).
- Wired at the two soft-refusal sites of command handling: the paged decode field reservation (`OriginalCommandField::reservation_demand` in `source-reader/🔤️.rs`, checked in `OriginalCommandDecode::field`) and `funded()` in `job/🛬️receiving/🏗️steps` (shared by the manifest parser, whose `Token` length quotes are the unbounded capacity demands). A refusal propagates as the step failure (`PluginCommandIngressStep::Refused` / retained decoded failure), not an idle poll.
- Test: `a_field_larger_than_the_finite_stock_faults_typed_within_bounded_turns` (`command-decode/🎟️original/🧪️tests`, test target `original-command-cursor`): 200,000-byte field vs 65,536-byte capacity stock faults `OwnershipLimit` in under 16 turns. That test target did not compile before (missing `entrypoint` feature on the dev-dependency, `encode_app_command` now returns `Result`); both fixed. Runner: `claude-spr-test.sh`. Result: 2/2 pass (the existing actual-binary-commands law stays green).

## Not landed: page-streamed decode (defect 2)
The 613k-item demand is not one decode step. The paged ingress already copies the field per page; the whole-command cost comes after decode: `OriginalManifestCommandReceiving` parses the full command bytes into one retained `DslValue` (every token a funded step, all retained until the handler consumes it) and the Puzzle import handler reads that whole value. Streaming needs a page-granular schema for the import command, an incremental parser owner in the pack intrinsic crate, and an incrementally consuming Puzzle handler, plus a component relink to prove it. No such schema or API exists, and a partial change would leave a parallel old path, so it was not started. With defect 1 landed, the constrained scenarios now fault typed instead of idling when the remaining stock cannot supply a step.
