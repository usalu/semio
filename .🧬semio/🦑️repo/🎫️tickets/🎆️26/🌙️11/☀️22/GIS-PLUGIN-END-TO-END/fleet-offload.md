# Fleet offload of Cargo units on g1-m07

## How offload works (no opt-in needed)

- `SEMIO_OFFLOAD` / `--offload=never|distribute|pin:<origin>`; policy default is `distribute` (`...remote-execution/🚀️offload/🧬️schema`). `repo cargo` and `repo run` wrap rustc and build scripts; every unit worth a round trip (recorded cost >= 2.5 s or none) goes to a fleet worker. Endpoint, instance and credentials come from the fleet facts (`.cache/f/cache-facts.json`) and this machine's signing identity. Nothing is configured by hand.
- Evidence of attempts: `.cache/b/r/m/u/x/offload.jsonl` (per unit) and `.cache/f/offload-counters/reason/*` (one byte per decline).

## Why the GIS runs did not offload (bug, not policy)

`~/.zprofile` exports a stale operator token `SEMIO_REMOTE_CACHE_TOKEN` (plus stale `SEMIO_REMOTE_CACHE_ENDPOINT=http://192.168.178.70:6090`, which does not answer). `openOffloadSessionV1` took any environment token as the bearer for the gRPC execution call and signed with the machine identity only when no token existed. The scheduler (fleet gate) accepts only its write token or a `submit` signature, so every `Execute` answered `16 Unauthorized`, classified `infrastructure`, and the unit compiled locally:

- 4841 `offload-local-fallback ... 16 Unauthorized` since 2026-11-23 (149 in the last 6 h, all lanes with the token in their environment); the 76 successes were runs without it.
- Probe (`fleet-offload-probe.ts`, GetCapabilities on grpc://192.168.178.70:8980): no credential FAIL, bearer env token FAIL (Unauthorized), signed `submit` OK.
- Other counters (`cheap`, `local-slot`, `not-portable`) are normal declines (cheap units, own slots free, build scripts that spawn processes).

## Fix

`openOffloadSessionV1` (`🚀️offload/🟦️.ts`) now returns `executionToken`: undefined (so the call is signed) when the endpoint comes from the fleet facts (no `SEMIO_REMOTE_EXECUTION_ENDPOINT`), no explicit port token is given and this machine holds a `submit` identity; an explicit endpoint keeps the operator token. Both execution sites (rustc units, commands/build scripts) use it.

Test: `🧪️tests/🌐️cluster/🔏️signed-fleet/🟦️.ts` new test "a stale operator token of the environment never replaces the machine's signature ..." (passes; the existing end-to-end offload test still passes).

Remaining caveat: the unit-cache uploader (`🛰️fleet/📡️client`) still sends the environment token as bearer to the cache, so a stale token can lose result uploads (seen as one missing action-cache put in a probe run). Unset the token for lanes (recipe).

## Recipe for lanes

```sh
unset SEMIO_REMOTE_CACHE_TOKEN SEMIO_REMOTE_CACHE_ENDPOINT   # stale values from ~/.zprofile
# SEMIO_OFFLOAD defaults to distribute; set it explicitly to be sure:
SEMIO_OFFLOAD=distribute repo cargo --store=shared --configuration=prototype -- test -p <crate> --lib -j 12
```

Equivalent per command: `env -u SEMIO_REMOTE_CACHE_TOKEN -u SEMIO_REMOTE_CACHE_ENDPOINT SEMIO_OFFLOAD=distribute repo ...`. Do not set `SEMIO_REMOTE_EXECUTION_ENDPOINT`.

## Proof run

`repo cargo --store=shared --configuration=prototype -- test --manifest-path <gismap Cargo.toml> -p semio-s-artifact-gis-gismap --lib -j 12` with the stale token still exported, under the shared lock (note: `-p` alone does not resolve the gismap package, the `--manifest-path` of `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/📦️packages/🦀️rust/Cargo.toml` is required):

- `.cache/b/r/m/u/x/offload.jsonl` in the run window: 0 `16 Unauthorized`, 20 `offload-run` (wgpu, wgpu-hal, naga, ... build scripts and units, on workers `ueli-workstation-mac-mini-m4-16gb-256gb-08-lan` and `Uelis-Mac-mini-4`; part of them by other lanes), 45 `not-portable` build scripts that spawn processes (expected).
- Scheduler (`repo remote-execution status`): `counters.completed` 15 -> 102, sum of workers' `offloadedIn` 1928 -> 2017, `failed` 0 -> 1, `retried` 0 -> 2.
- Local memory during the run: free percentage never below 36 % (lowest while the gismap crate itself compiled locally, see below), swap flat at about 6.5 GB.

## Next blocker (not offload, not fixed here)

The crate `semio_s_artifact_gis_gismap` itself is declined `not-portable`: its mutation derive (`...🧬️mutations/🎥️set-camera/🦀️.rs`) reads workspace files that no compile of the unit has recorded yet, so the first compile must run here (`offload/🗺️paths/🟦️.ts:253`: "it compiles here first, then it offloads"). That local compile peaks at 4584 MB, above the final link ceiling of 4096 MB of the warden (`🛡️warden/🧬️schema`, `ceiling`, closed carving list), which cancelled it; the run therefore ended with `host warden cancelled 1 of its processes`. Once one local compile of the unit finishes (dep file and input manifest recorded) it offloads. Options: carve the gismap crate along the domain taxonomy so the unit fits 4096 MB, or put it on the carving list; run it once on a calm machine or a worker (`--offload=pin:<origin>` does not help for the first compile).

## Native Hub placement comparison — December 4

The active fleet-enabled Hub reported 22 same-lane offload-run records and at least 95 fleet hits at 249 artifacts after about 15 minutes. A previous native Hub reached roughly 250 artifacts in 6–7 minutes on a different source cut. These observations are not an equal-cut timing comparison and do not establish the cause of the elapsed-time difference.

For a later fresh trusted launch, SEMIO_OFFLOAD=finals limits remote execution to primary linked Cargo units, excluding build scripts; eligible units still use distribute placement and local fallback. This does not select all expensive units: ordinary large library units are excluded. SEMIO_OFFLOAD=never keeps execution local; distribute offers eligible units opportunistically; pin queues units at a named worker. Unit-cache fleet reads are independent of this mode. Keep the existing managed compiler wrapper and trusted receipt path. Source: remote-execution/🚀️offload/📐️policy/🟦️.ts:128–149 and unit-cache/📜️script.ts:216.

The current authored policy supersedes the older 2.5-second statement above: the default estimated round-trip overhead is 8 seconds, replaced by the measured whole round-trip minus worker compile time; each new observation moves the estimate halfway (🚀️offload/🚦️admission/🟦️.ts:262–280). The gate prefers a locally admitted free slot and keeps measured cheaper units local except when Warden holds starts. An unmeasured unit can wait 15 seconds for a local slot; slot queue threshold is 1.5 seconds. Expensive means recorded local compile at least 120 seconds or learned placed peak at least 4096 MB; linked wasm may use a family estimate or 900-second seed. Such units ask for a fitting worker for up to 30 seconds; ordinary unmeasured units do not acquire an invented expensive classification. The policy does not expose a documented per-invocation numeric expense threshold. See 🚀️offload/🚦️admission/🟦️.ts:296–318, 📐️policy/🟦️.ts:128–133 and 🧬️schema/🔣️.json policy.

Current policy bounds upload to 300 seconds, download to 120 seconds, and normal queue to 8 seconds; saturated queue uses 120 seconds without enough samples, then 10× measured p90 bounded to 60–300 seconds (20 samples minimum). Pin may queue for 3600 seconds. These are phase limits, not an end-to-end ceiling; cache transfer bounds are separate. Compare later using equal source cut, cache state, grant, Cargo width and host pressure, and record lane-specific outcomes and overhead rather than attributing unequal-cut elapsed time to offload. No network request, build or live process change was made.
