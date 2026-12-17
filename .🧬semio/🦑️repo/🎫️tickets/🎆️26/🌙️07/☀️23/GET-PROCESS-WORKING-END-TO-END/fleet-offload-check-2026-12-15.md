# Fleet offload check (2026-12-15)

Read-only investigation of whether cargo units or whole native builds can be offloaded to the fleet from this 16 GB / 10-core Mac, while `repo ./📜️script.ts dev playground process3d react prototype` queues native-build units on the 1.8 GB compile budget.

## Short answer

Offload is on by default (`distribute`), but it does not work right now. Every unit falls back to local compilation, and the fleet cache is not serving hits from this machine. The switch exists (`SEMIO_OFFLOAD`, or `--offload=` on run commands), but the fleet scheduler refuses this client: its gRPC endpoint returns Unauthorized and no execution token is set.

## Status snapshot

- **Remote execution** (`mcp__repo__remote_execution_status`): configured, endpoint `http://192.168.178.70:8980`, scheduler `http://192.168.178.70:8981`, platform `darwin-arm64`, 128 jobs. The gRPC probe is `reachable: false, detail: "Unauthorized"`; `token: null`. Capabilities, API versions and digest functions are empty.
- **Fleet offload counters** (`mcp__repo__fleet_status`, section offload): fleet-run units 0, local 6, fell back 16502. Top reasons: `infrastructure` 16453, `local-slot` 34898, `cheap` 33686, `not-portable` 2607, `no-credential` 181, `no-endpoint` 26, `no-idle-machine` 571, `queue-timeout` 1050. Fleet origins: 8 ok, 13 retired. Retired-origin denials: 480740. g1-m13 is retired, so it is not a usable origin.
- **Remote cache** (`mcp__repo__remote_cache_status`): endpoint `http://192.168.178.70:6094`, read-write, reachable, authorised via fleet identity. Fleet-wide hits 184.7M, misses 72.8M. `SEMIO_REMOTE_CACHE_TOKEN` is not set in this shell (`present: false`). Recent rlib+rmeta cache divergences are non-zero (5 in the hour of 2026-12-14 18:00Z, 1 at 09:00Z on 12-15).
- **Capacity** (`mcp__repo__capacity_status`, read from the saved JSON): host 16384 MB total, 7864 MB available, swap 1358 MB used, load 7.25, pressure normal, 4 grants, queue empty, no deadlocks.

## Code findings

- Offload mode: `🧰️framework/.../🌐️remote-execution/🚀️offload/📐️policy/🟦️.ts` reads `SEMIO_OFFLOAD` (schema `🚀️offload/🧬️schema/🔣️.json`, line 988). Values: `never`, `distribute` (default per the README), `finals`, `pin:<origin>`. The `--offload` flag is extracted in `🧭️invocation/🟦️.ts:151`.
- Dev playground: `🎮️playground/📸️prepared/serial-growth.json` pins `offload: "never"` for the `generation3d` variant when `CARGO_BUILD_JOBS=1`. The native build (`🏗️native-build/🧩️component-pass/🟦️.ts:619`) skips fleet jobs entirely when `SEMIO_OFFLOAD=finals`.
- Stage cache counter bug: `🏗️native-build/🗃️stage-cache/🟦️.ts:164` hard-codes `fleetHits: 0`. Nothing increments it, so the dev log's `stage cache 0 local / 0 fleet hit(s)` does not show that fleet lookups missed. It is a counter that cannot report fleet hits.

## Recommendation

- Do not rely on `SEMIO_OFFLOAD=distribute` (or `finals`) for the process3d dev build until the scheduler accepts this client. The likely gap is the missing execution token and the Unauthorized probe; both need a fix on the fleet side. This was not verified, so treat it as a hypothesis.
- For memory relief on this machine, `SEMIO_OFFLOAD=never` plus lower `CARGO_BUILD_JOBS` is the only offload-free path that is known to work.
- Fix the hard-coded `fleetHits: 0` so cache hit reporting is trustworthy.
