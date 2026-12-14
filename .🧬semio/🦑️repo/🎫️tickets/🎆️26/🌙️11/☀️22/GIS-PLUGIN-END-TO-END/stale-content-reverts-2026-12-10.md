# Stale Content Written Back over Newer Files on December 10

## Observed

Between December 9 at 23:48 and December 10 at 01:29 CET, several live files went back to older versions. Their dependents were not reverted with them. No `overwritten`, `kept` or `conflict` event in `~/Library/Logs/semio-fleet-replica.log` names any of these paths, and `.cache/f/lost` holds no copy of the newer versions.

| File | Now | Dependents that still expect the newer version |
|---|---|---|
| Ticket `supervisor.mjs`, `supervisor.test.ts`, `supervisor-fixture.json` | Back to a 3,072 MiB floor; fixture case `20480` became `10240` | The running supervisor, launched with a 2,048 MB grant |
| `🤝️shared-worktree/🎣️tiers/🧬️schema/🔣️.json` (01:29) | No `EchoRevertPolicy` definition | `🎣️tiers/🟦️.ts:428` and `🎣️tiers/🦀️.rs:301` (`echo_revert_window_seconds`), `🔁️replica/🟦️.ts:892` |
| `🤝️shared-worktree/🩺️attest/🟦️.ts` (01:29) | No `reflogEntriesV1` export and no `reflog` field in `AttesterOptionsV1` | `🔁️replica/🟦️.ts:21`, `:187` and `:3116` |

## Effect

- `repo run repo-mcp:install` failed on the `EchoRevertPolicy` TypeError. No native repo generation has been built since December 9 at 00:09, so its embedded host-capacity contract is stale and every capacity growth step fails with "capacity contract changed".
- `🔁️replica/🧪️tests/🪞️echo-revert.ts` fails to load: `Export named 'reflogEntriesV1' not found`.

## Repairs

- Supervisor files: the 1,024 MiB floor was reapplied, failing test first (6 of 6 pass).
- `EchoRevertPolicy`: added to the tiers schema with `windowSeconds: 60` and a bilingual description, because the definition did not exist in `HEAD` either.
- `reflogEntriesV1`: **open**. The peer that wrote the reflog attestation has to restore `🩺️attest/🟦️.ts` (the function, the `reflog` option and their schema). Reconstructing lost code by guesswork would hide the regression.

- `🔬️typecheck/🧠️heap/🟦️.ts`: the parent `🔬️typecheck/🟦️.ts` (01:43) imports and re-exports `typecheckHeapMegabytesV1` from it, but the module did not exist, which blocked every sealed promotion. I created it with the committed implementation, importing the policy JSON directly so there is no import cycle. `🚒️edit-health/🧪️tests/typescript-memory.test.ts` passes 9 of 9, and promotion is green again (snapshot `f7af9a0fbd40`).

## Suspected Cause

The pattern fits the echo-revert defect itself: a local tool or an editor buffer writes the content an apply just replaced. That is exactly what `EchoRevertPolicy` is meant to hold back, and it could not take effect while its own schema definition was missing.
