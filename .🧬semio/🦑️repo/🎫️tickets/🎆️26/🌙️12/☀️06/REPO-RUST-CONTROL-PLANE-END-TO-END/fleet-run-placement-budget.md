# Fleet run placement budget

The source-backed scheduler run `20261220T013134769Z-14933-pwn926` refused a compact `test-file` request with `--memory=256` using the catalogue's implicit 3,072 MB placement threshold. The command filled in omitted headroom from the catalogue before it had settled the request's operation budget, then skipped the placement adjustment whenever memory was explicit. Equality with the catalogue value also made an explicitly requested headroom indistinguishable from an omitted one.

The command now preserves omission of headroom until the remote client has resolved the operation. Automatic placement uses the larger of the explicit headroom and the worker's effective operation memory. The scheduler peak property uses the same effective operation memory. The worker's separate enforcement of its physical reserve, operation floor, upper bound and actual reservation remains in place. Named worker selection is unaffected.

For `test-file --memory=256`, the current measured-operation catalogue imposes a 512 MB operation floor. An implicit placement now searches for 512 MB of usable room. The worker still keeps the separate 1,024 MB physical reserve. An explicit `--headroom=1600` filters automatic placement at 1,600 MB while leaving the operation's scheduler peak at 512 MB. Lower explicit headroom cannot bring placement below the effective 512 MB budget.

## Verification

The portable command-to-wire cases use independent SQLite decisions for the worker floor and cap, explicit and learned memory, requested headroom, scheduler ledger room and physical reserve. They verify the chosen threshold and scheduler peak through injected scheduler and transport ports. The original source failed on the compact case in `20261220T013504426Z-21286-iqnv7y`. The updated source passed all nine cases in `20261220T013554076Z-23032-5og2u2`. The wider command, ranking, measured and exact-budget suites passed 30 tests in `20261220T013654251Z-24838-1gflcj`. Four selected worker, target and parser checks passed in `20261220T013654253Z-24837-qzjof2`. The scoped diff check passed in `20261220T013654247Z-24836-66ebf4`. No rollout was performed.
