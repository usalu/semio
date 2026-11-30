# 🪞️ Selection Lost `persist-skipped` 2026-11-29

## Root cause
The selection is NOT lost for the user; the check is wrong. `revalidate_and_persist_interaction_state` (`$F/🔌️plugin/🧵️instance/🖼️render/📥️staging/🧭️interaction/🦀️.rs`) compares the witness of the dispatched pick (`rows=object:beam-kvh-c24`) with the witness of `interaction_selection_snapshot`. That snapshot always lays a framework-owned `vortex` mirror of the flat leftover ids over the state (`🧵️instance/🏪️stores/📥️staging/🖼️render/🦀️.rs`), so the readback reads `rows=..;vortex=..` and never equals the dispatch. With the store unchanged (re-pick of an already stored selection: `minted=false`, a legitimate no-op, validated == dispatched) `interaction_selection_loss_v1` therefore answered `persist-skipped` although `rows` read back intact. `domains=rows:12` and the equal validated witness confirm nothing was pruned. `persist-skipped` itself stays a real verdict: it is correct when the dispatched domain does NOT read back.

## Fix
- `$F/🔌️plugin/🕹️interaction/🧭️topology/🦀️.rs`: new `interaction_readback_of_dispatched_domains_v1` keeps only the domains the dispatch named (reuses `interaction_without_undeclared_domains_v1`). A mirror is a projection and cannot be lost; a dispatched domain that is missing or emptied still compares unequal.
- `$F/🔌️plugin/🧵️instance/🖼️render/📥️staging/🧭️interaction/🦀️.rs`: the readback witness is built through it. `interaction_selection_loss_v1` is unchanged, no assertion weakened.
- Test `a_vortex_mirror_in_the_readback_is_not_a_lost_pick` in `$F/🔌️plugin/🧪️tests/🕹️interaction-selection-laws/🦀️.rs` (`$F` = `🧰️framework/🛍️products/💻️os/🔨️modules`): the exact journey shape yields `None`; an emptied `rows` with a surviving mirror still yields `persist-skipped`.

## Ran
`cargo test interaction_selection_laws` in `🕹️interaction/📦️packages/🦀️rust` (native, capacity grant 3072 MB; repo rustc launcher not executable so RUSTC overridden): 7 passed, 0 failed, including the new test. The instance-crate call site was not compiled natively (it needs the wasm build); the change there is a one-line wrapper of an existing call. Also fixed a pre-existing compile break in the same test file (`Default::default()` for `SelectionMode`, now `SelectionMode::Multiple`). Log removed with the generated folder policy: `🗑️generated/selection-lost-test.log`.

## Wasm
YES: the guest runtime (`eprintln!` source) is wasm; the journey error disappears only after the combined rebuild.

## Open
None.
