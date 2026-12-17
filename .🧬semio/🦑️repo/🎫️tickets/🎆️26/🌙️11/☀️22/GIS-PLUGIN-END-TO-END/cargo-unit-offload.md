# Cargo unit offload: a unit above its parent grant leaves instead of waiting (run 20261215T123052131Z-58788-vvtayw)

## Observation

`semio_os_mcp_plugin_runtime (host)` is estimated at 3379 MiB, the parent grant of the build allows 2048 MiB (`--parallelism=1`, pin door admission 1660 MB). The broker queued the unit for its 900 s `queueMilliseconds`, then refused it (`[parent-memory]`, exit 75, text names "a fleet worker" as the remedy). The run log has no `[unit-cache]`, offload or placement line for this unit, and no unit event was appended to `.cache/b/r/m/u/x/` after 10:38 (the last `offload.jsonl` row is 10:33), so the decision of the unit was invisible.

## Root cause (code reading, no cargo run)

1. The broker already knows the condition exactly: its `headroom` preview answers `growthRequired` when the unit's prediction exceeds the available grant (`🎟️admission/🟦️.ts`, `wait = growthRequired || ...`). `brokerWouldWaitV1` flattened that to `wait: true`, which the gate `offloadGateV1` treats like any short memory wait. A unit with a recorded cheap local cost (`worth = cheap`), an unmeasured unit, or an expensive unit with no worker fit all return `cheap`, `unmeasured` or `final-wait` BEFORE the broker is asked, so the unit stayed local, took the compile path, and the scheduler waited 900 s for a grant that can never grow on a 16 GB host with a 3276 MB floor. `local-slot` was also returned for `wait` only, never for growth.
2. Only `pin` offered unconditionally; under `pin` or `distribute` a refused unit (exit 75) was re-offered by `settleRefusedUnitV1` without `queue`, so a busy pinned worker made it "no-idle-machine" and the retry loop waited again.
3. No line was printed for the decision (`placement()` prints only for finals), nor for the reason an attempt stayed local, so a failed pinned attempt (auth, no credential, pin-failed) was silent.
4. gRPC `Unauthorized`: `repo remote-execution status` presented the cache operator token as bearer whenever it was set (`token?{}:signed`), while the offload session signs with the machine's fleet `submit` identity when the endpoint comes from the fleet facts. The scheduler refuses the operator token, so the probe reported `Unauthorized` / `reachable:false` when the token was in the environment and `capabilities:true` when it was not. The offload path itself already signed correctly; two copies of the rule disagreed. No credential entry is needed: the identity is the fleet facts' `submit` signer already on the machine.

## Fix

- `offloadGateV1` (`🏗️build/🌐️remote-execution/🚀️offload/🚦️admission/🟦️.ts`): the `broker` signal has a fourth verdict `growth`. In every mode that may offload, a unit whose estimate exceeds the parent grant goes to the fleet and queues there (reason `beyond-grant`); asked only where the unit would otherwise stay local (`cheap`, `unmeasured` before its slot wait, `final-wait`, the local-slot branch, the tail). `pin`, `never` and fleet-required are unchanged.
- `📜️script.ts`: the gate's broker signal reads `brokerHeadroomV1` (`growthRequired` becomes `growth`); the refused-unit offload (`settleRefusedUnitV1`) now queues (`queue:true`).
- Decision log for every unit (not only finals): `unitOffloadLineV1` (`🗃️unit-cache/🏁️placement/🟦️.ts`) prints `[unit-cache] offload-decision {"crate","target","mode","offload","queue","reason","detail"?}` for the gate decision, for the ineligible and refused-crate-type returns, for the result of the attempt (`attempt-<reason>` with detail, or `attempt-done`) and for the refused-unit offload (`refused-offloaded` / `refused-<reason>`). Nothing is printed under `never`.
- Credential: `remoteExecutionCredentialV1` (`🌐️remote-execution/🧭️endpoint/🟦️.ts`) is the one rule (signer + fleet-facts endpoint signs, else token bearer, else signer, else none). The offload session and `status` (capabilities probe and scheduler `/status`) both use it.

No Rust was edited.

## Tests (schema-first vectors plus independent oracle)

- `🚀️offload/🧪️tests/🚪️gate/🔣️.json` v4: asked lists of `final-wait`, `cheap` (2), `unmeasured`, `headroom` (1) updated, five new `beyond-grant` / pin cases; oracle `🐍️.py` (Python) updated and the exhaustive combination test now also runs `broker=growth` (about 20 900 expects).
- `🏁️placement/🧪️tests/offload-decision.json` plus `offload-decision.py`: Python writes the same lines as `unitOffloadLineV1` (bounded, `never` silent).
- `🧭️endpoint/🧪️tests/credential.json`: nine vectors, oracle is a SQLite `case` expression (`bun:sqlite`).

Results (`repo test-file`), before then after:

| suite | before | after |
| --- | --- | --- |
| offload gate | 5 pass | 6 pass |
| refused-unit | pass | 10 pass |
| endpoint | 5 pass | 6 pass |
| placement | 1 pass | 2 pass |
| headroom-first, failure-event, alone, light-slot, offload finals | not run | 7, 1, 1, 4, 5 pass |
| fleet-endpoint (command tests) | not run | 2 pass |
| offload `🧪️tests/🟦️.ts` | not run | 42 pass, 1 fail: "single admission decision says wait under critical pressure" (`localUnitAdmissionV1`, host probe; code not touched) |
| command `🧪️tests/🟦️.ts` | not run | 7 pass, 1 fail: "unused message status.progress" (texts catalog of the status split; not touched; HEAD already has no user of that message) |

The last two failures are not caused by this change (their code paths are untouched) but were not run before it either.

## Not proven

The failing run left no wrapper line, so reading cannot prove which branch kept the unit local (gate `cheap` on a recorded cost, or a silent failed pinned attempt). The new decision lines will show it. If `repo rustc` is a sealed compiled wrapper (`🏁️entry.ts`) rather than the checkout script, the edit reaches a build only after that wrapper is rebuilt; the first `offload-decision` line in the next run proves which it was.

## Rerun for the GIS agent

```
SEMIO_OFFLOAD=pin:g1-server repo cargo --store=shared --configuration=prototype --parallelism=1 -- test -p semio-os-mcp-workspace --test gis_native_load a_gis_terrain_genesis_document_loads_within_the_native_load_budget -- --exact --nocapture
```

Expect `[unit-cache] offload-decision` for `semio_os_mcp_plugin_runtime` (`pin`, then `attempt-done`, or `attempt-<reason>` naming why it stayed). To exercise the grant rule instead of the pin use `--offload=distribute` in place of the variable (expect `beyond-grant`). Before: `repo remote-execution status` should now report `reachable:true` with the token set.

## Follow-up: native `repo cargo` had no offload layer

Install 1 (generation `58b677a0…`) and install 2 (`1016e343…`) did not change `native-load6`/`native-load7`: no `offload-decision` lines, `gis_native_load` (est 5419 MiB vs grant 2310/2405) refused after 900 s. Root cause: the native `repo cargo` session (`🏗️build/⌨️command/🦀️cargo/🛤️session/🦀️.rs`) sets `RUSTC_WRAPPER=<repo>` and `repo` runs only the Rust scheduler (`semio_framework_repo_compiler_scheduler`). The TS unit-cache wrapper with its gate (`offloadGateV1`) and refused-unit engine only runs in the `repo run` driver chain, so every earlier fix was unreachable here.

## Native offload hook (one engine)

- Schema first: `Policy.offloadHook` in `🎟️admission/🧬️schema/🔣️.json` (setting `SEMIO_OFFLOAD`, `never` switch-off, entry `--semio-unit-cache-offload`, `localExit` 69, `probeMilliseconds` 5000, script path).
- Rust scheduler (`🎟️admission/🦀️.rs`): before admission it sends a `probe` (no queueing); on `growthRequired:true` it runs `repo <script> --semio-unit-cache-offload <rustc> <args>`; on a `[parent-memory]`/final refusal it runs the same hook before reporting the refusal. Exit 69 keeps the unit local (normal admission); any other status is the remote status. `SEMIO_OFFLOAD=never` disables it.
- TS entry `offloadNativeUnitV1` (`unit-cache/📜️script.ts`) calls `offloadRefusedUnitV1` (`🔁️refused-unit/🟦️.ts`), the same function the unit-cache wrapper's refused-unit retry now uses (queue + beyond-host wait, pin/distribute, outputs written to the unit's out dir, `offload-decision` logged). No second implementation.
- Tests: `🧪️tests/🔁️refused-unit` (engine vectors `offload-hook.json` + SQLite oracle, 12 pass), `🎟️admission/🧪️tests/🪝️offload-hook` (Rust constants equal schema, probe and fallback present, 2 pass), `⌛️deadlines` 10 pass; headroom-first 7, failure-event 1, alone 1 pass.

## Door: offloadable cargo runs take their reduced start at once

Symptom: the verification cargo (generation `49c9924a…`) waited at the capacity door ("wants 1 job(s), 6404 MB", spare 2264 MB) because the run is priced at the learned test-binary peak (5419 MiB) and the reduced start (`floorMegabytes` 2112) only applied after the head-of-line wait, so the unit never reached the broker or the offload hook.

Fix (schema first):
- `host-capacity/🧬️schema/🔣️.json`: `Request.offloadable` (boolean, EN/DE description).
- `host-capacity/🦀️cargo-grant/🧬️schema/🔣️.json`: `Policy.offload` (`SEMIO_OFFLOAD`, `never`); Rust `cargo::offload_allowed()` and TS `cargoOffloadAllowedV1()` read it (every mode but `never`).
- Decision, both engines: a request with `floorMegabytes < minimumMegabytes` is relaxed to its floor at once when `offloadable` (`relaxedOf` in `📏️decision/🟦️.ts`, `relaxed` in `📏️decision/🎫️queue/🦀️.rs`).
- Request builders: `Request::offloadable` (`📏️decision/🧭️run/policy.rs`, wire field `offloadable`), set in `🎫️gate/🚪️selection/learning.rs`; `boundCargoRequestV1(…, offloadable)` called with `cargoOffloadAllowedV1(environment)` from `🧰️tools/🏃️run/🟦️.ts` and the library `host-capacity/🟦️.ts`.
- Tests: `host-capacity/🧪️tests/🚀️offloadable` (vectors + Python oracle, decision engine at the door; 2 pass); `🧪️tests/🦀️cargo-grant` (existing heavy-after-light test now runs under `SEMIO_OFFLOAD=never`, new counterpart under `distribute` admits the heavy crate without waiting; 26 pass); orchestration 4, frozen 1, graph-read-precedence 5, starved-minimum 3 pass. `host-capacity/🧪️tests/🟦️.ts` fails 6 on extra `chargedMegabytes`/`laneMegabytes` keys from another agent's in-flight gate edits (not touched by this change).
- Rust edits are uncompiled until the next `repo run repo-mcp:install`.
