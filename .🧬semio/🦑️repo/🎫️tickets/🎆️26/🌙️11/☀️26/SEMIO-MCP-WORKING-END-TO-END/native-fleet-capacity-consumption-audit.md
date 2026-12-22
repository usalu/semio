# Native MCP Fleet and Publication Audit

At approximately 23:02 UTC, `repo fleet why-not-ready --json` returned `store-unavailable` and no worker rows. The host telemetry section was separately available: g1-m01 reported Darwin/free, 7,197 MB available and executor idle; g1-m21 reported Darwin/free and 7,950 MB but no executor record. Host free is not a fleet admission decision.

The remote-execution scheduler answered with Darwin arm64 workers. A fresh status sample reported g1-m12, g1-m07, g1-m18 and g1-m02 with `headroom: true`, zero running, and 2–5 second heartbeats; g1-m11 and g1-m01 had headroom with one running. Actual offer eligibility depends on the exact action platform, linker, SDK, toolchain, admission and capacity. These observations do not prove that the queued MCP bin action can be claimed, especially given the recorded unanswered offer.

The maintained stock consumer selects the publication under the compiler store for the exact manifest and mode, checks its owner marker and inventory/source receipt, and snapshots executable bytes for the child. An unrelated remote-cache object or a distribution build is insufficient proof of the current stock publication. Existing reachable remote cache status does not identify a current matching OS MCP publication. A read-only peer mesh request for the g1-m01 publication marker and source receipt did not answer in the observed interval and was cancelled. No matching peer executable or source receipt was established. Mesh reach listed the candidate peers reachable, which is not an artifact or readiness proof. The mesh command itself reported that the repository automatically started a background implementation promotion while serving its last promoted snapshot.

No compiler or fleet action was launched. An evidence-based next decision is to keep the authentic current local wait/offer and use the registered scheduler and publication readers once their admission or peer receipt answers; do not inject a binary or infer a match from host idle state.

## Declared Fleet Route

The authored operation catalog allows remote `run` for one target, with `--source=live|snapshot`, optional exact snapshot digest and `--exclude-dependencies`, and normal signed replica-cut and admission checks. Candidate shapes, not dispatched here, are:

```text
repo fleet run --on g1-m07 --platform=darwin-arm64 --seconds=14400 --memory=6144 run --source=live -- @semio-tech/framework-os-mcp-rs:build:prototype
repo fleet run --on g1-m07 --platform=darwin-arm64 --seconds=14400 --memory=6144 run --source=live -- semio-hub-note-component:component-model:prototype
```

The runtime parser accepts only flags declared on the remote operation. That list has no `--dry-run`; fleet run execution enters `runRemoteOperationV1` after parsing. The general help mentions dry-run, but this inspection does not establish a safe no-dispatch dry-run for this fleet subcommand, so none was tried. Read-only `why-not-ready` subsequently reported g1-m07 setup ready and scheduler registered, fresh heartbeat/record; g1-m01 and g1-m21 were unverified with stale readiness records, g1-m12 was in repo-mcp 2/6 and g1-m18 in native 1/6. A ready record is neither a grant nor proof the exact source cut and 6144 MB fit.

The registered remote `cargo build` is restricted to wasm32 targets and can return bounded, digest-verified named wasm files to `--output`. The worker harvests artifacts only for that operation, and the requester fetches them only when an output is declared. The remote `run` operation declares no output/adoption for native or model products; its normal return is status and bounded log tail. A successful peer target does not by itself place a source-matched managed binary or verified Note model into local stock custody. The native stock consumer still requires its own current publisher marker, source receipt, leased product and verified executable bytes. No new fleet work was launched.

## 23:25 UTC Memory Check

No nonlocal Darwin worker was established as both ready and holding 5,888 MB of physical and governed available memory. The scheduler reports only a coarse headroom boolean: it was true for m13, m11, m14, m12, m01 and server, and false for m07. The fleet workers section refused because the shared fleet store was blocked by a network-volume consent prompt. Read-only mesh status requests to m13, m11 and m14 did not answer in the observed interval and were cancelled. These facts do not prove a candidate meets the requested threshold; no work was dispatched.

## 01:52 UTC Final-Link Check

The full readiness query returned `store-unavailable`. Physical host telemetry and the scheduler showed m11 (7,167 MB) and m18 (7,285 MB) as idle Darwin arm64 workers with coarse headroom. Targeted readiness then answered: m11 is `unverified-record` because setup is not confirmed for its origin; m18 is at native 1/6 with `Physical Bun installation receipt required`. Neither qualifies as ready, and governed available memory above 4,096 MB was not observed. No native final offer was dispatched.
