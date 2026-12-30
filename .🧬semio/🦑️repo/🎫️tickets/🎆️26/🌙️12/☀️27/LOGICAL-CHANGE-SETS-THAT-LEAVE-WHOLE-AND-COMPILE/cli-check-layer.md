# CLI check of the old-unsent command (prepared, not run)

29 December 2026. Runs only on the coordinator's word, after the present step. Nothing here lands.

## Layer

`~/.local/share/semio/cli-check-layer-CHECK-stage` (87 files), laid in this order, later over earlier:

1. `next-binary-stale-base-stage` (frozen 11:07, HOLD)
2. `mcp-cache-disk-stage` (HOLD)
3. `replica-command-rows-stage`
4. `old-unsent-release-stage`

`replica-command-rows-stage` is **not** contained in `old-unsent-release-stage`: that one has the two rows and the `mod tests` line, but not the test file `🌳️command-tree/🧪️tests/🦀️.rs`. Its two rows are also in the stale-base stage, byte for byte the same `root.json`.

If a stage moves or live moves, rebuild the layer before the run.

## Commands, one after the other

Environment: `SEMIO_REPO_SELF_REINSTALL=off` before every `repo` call (the installed program may otherwise reinstall itself on the hub), and `SEMIO_LAND_RUST_REMOTE=never SEMIO_LAND_REMOTE=never SEMIO_REPO_CHANGES=off`. If a call answers "older than the checkout's contract": start nothing, tell the coordinator.

```
export SEMIO_REPO_SELF_REINSTALL=off SEMIO_LAND_RUST_REMOTE=never SEMIO_LAND_REMOTE=never SEMIO_REPO_CHANGES=off
repo stage cargo ~/.local/share/semio/cli-check-layer-CHECK-stage --store=shared --configuration=prototype -- test -p semio-framework-repo-cli-command-tree -p semio-framework-repo-cli-replica-verbs -p semio-framework-repo-mcp
repo stage cargo ~/.local/share/semio/cli-check-layer-CHECK-stage --store=shared --configuration=prototype -- check -p semio-framework-repo-cli --bin repo
```

While they compile: compare the overlay with the layer by checksum before a green counts (`overlay-proof.py <stage> <log> <out>`).

## Tests that must run

| Package | Test |
|---|---|
| `semio-framework-repo-cli-command-tree` | `tests::every_command_has_a_row_and_every_row_a_command` |
| | `tests::a_catalogue_without_the_two_replica_rows_is_named` |
| `semio-framework-repo-cli-replica-verbs` | `old_unsent_list::tests::lists_and_releases_as_the_vectors_say` |
| | `old_unsent_list::tests::release_without_a_named_target_shows_the_list_and_writes_nothing` |
| | `old_unsent_list::tests::a_waiting_order_is_never_replaced` |
| | `old_unsent_list::tests::without_a_list_nothing_is_held_and_every_message_has_both_languages` |
| `semio-framework-repo-mcp` | `published_surface_lists_exactly_the_shared_tools_through_mcp` |
| | `neutral_build_invocations` |

A filter that matches no test must not count as green: check these names in the output.

No test calls `repo replica` on a real checkout; the verb tests work on scratch folders.
