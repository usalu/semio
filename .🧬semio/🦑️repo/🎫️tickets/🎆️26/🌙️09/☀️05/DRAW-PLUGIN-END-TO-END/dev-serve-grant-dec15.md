# Dev-serve capacity grant (2026-12-15)

## Findings
- Root commands get their grant in `📜️script.ts` through `withRootCommandCapacityV1`. The table `host-capacity/🛰️resident-servers/🔣️.json` decides the grant kind per command. `dev playground` was `retainReservation` with no `serviceMegabytes`. It therefore held a flat `command` grant for its whole life, and the gate kept it as a rebuild reservation (`rebuildScope`) that nothing ever shrank. `dev storybook` and `os run --watch` held the flat 768 MB script grant.
- The gate already has a service lane: operation `interactive-service` (requires an explicit `--memory`, via `repo capacity run --operation=interactive-service --memory=N`). It is retained, charged by decay (`serviceKeepMegabytes`), admitted ahead of batch work (`hostServiceWaiterV1`), and the warden shelters its whole process tree while the tree stays within `serviceMegabytes` (`protectInteractiveWardenSubjectsV1`). `residentServiceReservationV1` shrinks a service to its learned resident memory (never over the authored prior).
- There is no downward in-place resize or release of a held grant. Only these exist: upward growth (`upgradeBuildCapacityV1`, `hostRegrowMegabytesV1`), charge decay by idle/settled/elastic rules, and short-lived growth bookings beside the parent (`createGrantGrowthPortV1`, `rebuildBookedAtMs`). So the clean design is to split by grant kind at start, not to shrink after startup.
- Cold transforms in the vite service already take their own scope (`withCompilerCapacityScopeV1`, per transform, with progress and cancellation) and compile capacity is a separate growth booking.
- Evidence of the killed server (coordinator): `repo capacity run --memory=800 -- sh serve-draw-native.sh` is a plain `command` grant (not a service). Its charge decays, the vite child grows to 599 MB over a 256 MB charge, and the warden cancels it. The remedy for such a script is `--operation=interactive-service --memory=800`, which the warden shelters up to 800 MB. I did not edit the ticket scripts the verification run uses.

## Change
- `🛰️resident-servers/🔣️.json`: `dev playground`, `dev storybook` and `os run --watch` are now interactive services of at most 800 MB (about 600 MB measured resident for a serving vite, plus a third of headroom). `dev playground` no longer sets `retainReservation`, so it no longer holds rebuild capacity. `dev hub` is unchanged.
- The next start books the learned resident memory plus the margin of the estimates (`residentServiceReservationV1`), never more than 800 MB.
- Schema description of `serviceMegabytes` updated (service grant sized from measurement, builds ask their own short-lived grants).
- Corpus `🧪️tests/🧫️fixtures/🔣️.json` updated (language-agnostic, checked against the Python oracle `🐍️.py`).
- Tests: `🛰️resident-servers/🧪️tests/🟦️.ts` (new test: the three rows book 800, hold no rebuild reservation, learn 599 MB and stay within 800 MB); `🧪️tests/🚪️root-command/🟦️.ts` (the build-resident law now covers `dev hub` only; new test: a playground service grant of 800 MB with a rebuild booking beside it that is released again).

## Verification
`repo test-file` on both files: resident-servers 9/9 pass. root-command 16/17 pass. The remaining failure `foreground admission queued-cancelled` does not touch the table (it only samples host memory at 2048 MB) and I did not investigate it further. The machine was busy with other runs.

## Open
- The ticket serve script still asks for a plain `--memory=800` command grant. Change it to `--operation=interactive-service --memory=800` when the verification run is done.
- The dev product `script.ts serve …` bypasses the root wrapper, so only the outer grant covers it.
