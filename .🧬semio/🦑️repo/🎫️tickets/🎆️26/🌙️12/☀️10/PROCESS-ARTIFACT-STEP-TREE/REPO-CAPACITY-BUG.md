# `repo capacity run --memory` Refuses Every Command After Convergence

Observed on g1-m13, 2026-12-11, on the converged tree (repo tool roots reset to fleet `2dab52f85178`).

## Symptom

```
[capacity] admitted command: 1 job(s), 3500 MB reserved (9577 MB available, 3276 MB floor)
HostCapacityRefused: An explicit capacity command requires a live reservation of at least 3500 MB and 1 core(s) held for the full command. The current grant supplies 0 MB and 0 core(s).
refusal: exactGrantRequired
```

The gate admits the command, then `run` in
`🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/⌨️command/🟦️.ts:136-138`
reads the grant back with `readLiveHostCapacityReservationV1` (`🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🟦️.ts:87`) and gets `undefined`, so every explicit `--memory` run is refused. No grant variables were inherited from the shell.

A second, independent issue: on this 16 GB host the gate offers at most ~3.6 GB, so a request of `--memory=5500` or `--memory=7000` can never be admitted. The previous chains waited 2 h+.

## Workaround Used in This Ticket

`run-retry.sh` calls `repo cargo --store=shared --configuration=prototype -- test …` directly; `repo cargo` admits itself through the scheduler (`runScheduledInvocationV1`). Builds still run one at a time from this ticket.

## Owner

Repo tool / host-capacity. Not fixed here: the tool roots were reset to the fleet version during convergence and the fleet may already carry a fix that this machine cannot receive while the replica daemon is down.
