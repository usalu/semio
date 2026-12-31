# 🛰️ Audit: can `repo fleet run --on=<machine>` carry live agent sessions?

Read-only audit. No file changed except this one. Base: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build` (abbreviated `build/` below).

Legend: **[read]** = seen in the source at the cited line. **[inferred]** = my reasoning from read code, not verified by running anything.

## Verdict (short)

**Not possible as it is for live sessions.** The existing `fleet run` transport is a signed, one-shot, catalogue-bound remote call: start one of 13 fixed operations, get a live stdout stream and one final result, and cancel by killing the process tree. It has no stdin, no session identity, no attach, no send and no interrupt that keeps the process alive. Any session verb needs new catalogue rows plus new code in the `repo` program. That code is part of the native `repo` build, which the `native` hold blocks from being installed or published. So "no new verb, no held program" cannot both hold. One new ssh verb in the gate is the smaller change, but it still needs the same held `repo` change to implement the session logic on the worker.

## 1. Signing, checking, admission; command list; what a new command is

**Signing (client side)** [read]
- Every request is signed Ed25519 by a role key (`submit`, audience `execution`). Canonical string: `semio-fleet-v1 \n audience \n origin \n role \n timestamp \n nonce \n METHOD \n target \n content-sha256`. Header `Authorization: Semio-Fleet o=… r=… a=… t=… n=… s=…` plus `x-semio-content-sha256`. `build/🌐️remote-cache/🛰️fleet/🪪️identity/🟦️.ts:173` (canonical string), `:186-189` (sign). Scheme/skew constants at `:28`: `SKEW=60000` ms.
- The offload client signs each execute call with `fleetHeadersV1(workspace,"submit","execution",…)`: `build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🔌️client/🟦️.ts:274`.

**Checking (worker side)** [read]
- Signed-request gate: audience match, clock within 60 s, nonce replay window (lifetime 2×skew). `build/🌐️remote-cache/🛰️fleet/🪪️identity/🟦️.ts:410` (doc), `:419` (window). Gate type `createFleetGateV1` at `build/🌐️remote-cache/🛰️fleet/🪪️identity/🛂️gate/🟦️.ts:27`. Nonce window at `🪪️identity/🪟️nonce-window/🟦️.ts:17`.
- Replay table is bounded (`maximumNonces`), refuses with 503 when full (`🛂️gate/🟦️.ts:8`).

**Admission of a request on the worker** [read] `build/🌐️remote-execution/🚀️offload/🛰️remote-operation/👷️worker/🟦️.ts`:
- `begin` at `:52`. Schema check of the request (`:54`), operation resolved against the catalogue table (`:62`), target must be this replica (`:67`), capability must be offered and not withheld (`:68-69`).
- Replica must hold the requester's cut and every base (`:79-80`).
- Memory headroom: `available` vs `budget.memoryMegabytes + 1024` reserve (`:104-105`).
- Process-matrix readiness and signing identity (`:107`, `:109`).
- The command line is built from the catalogue, never from a request string: `argv:[input.repo, ...resolved.argv]` at `:136`. Environment is the worker's own, filtered by holds, with `SEMIO_TEST_FILE_OFFLOAD=never` (`:131`). The requester's environment is not forwarded.

**Command list and where it lives** [read]
- Allowed set = catalogue rows with `remote.mode === "allowed"`. Table built at `build/🌐️remote-execution/🚀️offload/🛰️remote-operation/📐️policy/🟦️.ts:109-116`. Catalogue JSON: `build/⚙️operations/🔣️catalog.json`.
- Thirteen ids, read with a script: `run` (3600 s, 1536 MB), `test-file` (1800 s, 3072 MB), `typecheck`, `graph` (28800 s), `tools setup|verify`, `cargo check|build` (14400 s max), `cache gc`, `leases status`, `fleet clean`, `doctor`.
- `run` takes typed args (`configuration` choice, flags, etc.), not a shell string. No operation is "start a long-lived interactive process".

**Is a new command a data row or code?** [read + inferred]
- The catalogue row is data. The argv is built from it, so a row names a `repo` subcommand.
- The subcommand itself must exist in the `repo` program that the worker spawns (`input.repo`). That program is native code (`🔩️native`). **[inferred]** A new session command therefore needs code in the native `repo`, not only a JSON row.

**Which program loads it, and holds** [read]
- Holds file: **`build/✋️holds/🔣️holds.json`** (the literal name `holds.json` does not exist; the find returned nothing, the file is `🔣️holds.json`). It declares `self-reinstall`, `fleet-host`, `worker-status`, `native`, each with `"released": []` (`:4-7`). No origin is released, so all four are held on every machine.
- What they stop: installers and publication, not command execution. `publicationHoldV1` (`build/✋️holds/📤️publication/🟦️.ts:16`) refuses to publish unless the origin is released. `refuseHeldInstallerV1` (`✋️holds/🟦️.ts`, near `:139`) stops installs named by the held hold. `remoteOperationHoldEnvironmentV1` (`✋️holds/🟦️.ts:131`) passes the markers into the worker's child env.
- **[inferred]** Running a catalogue op is not itself held. Changing the native `repo` (a new subcommand) means a build plus install, which `native` holds. So a new session subcommand is blocked by the hold, which is the requirement this audit set out to respect.

## 2. Transport

- **Connection**: gRPC over HTTP to the scheduler endpoint (`connectGrpcV1`, `build/🌐️remote-execution/📊️status/📥️observation/🟦️.ts:46`). The requester (client) connects to the scheduler; the worker pulls its action from the scheduler. The worker never accepts an inbound connection from the requester **[inferred from the scheduler-action design]**.
- **Shape**: one request (action with one input file, the JSON request), one final result (`RemoteOperationResultV1`, `📐️policy/🟦️.ts:52`). Live output is a second, pull-based stream: worker writes stdout chunks to the content store under keys `sha256("checkout-test-chunk/<nonce>/<index>")`; the requester follows them (`🔌️client/🟦️.ts:269`, `CHECKOUT_TEST_POLICY_V1.stream` at `build/🌐️remote-execution/🚀️offload/🔬️checkout-test/🧬️schema/🔣️.json`: `flushMilliseconds 400`, `pollMilliseconds 600`, `maximumChunkBytes 16384`, `maximumChunks 4096`).
- **Output while it runs**: yes, stdout/stderr chunks, plus progress (`done/total`, rate, ETA) via `createRemoteProgressV1`. Progress is written to the requester's registry file `f/remote-operations/requests/<nonce>.json` (`📋️registry/🟦️.ts:7-16`), read by `fleet status`.
- **Input to a running command**: none. No stdin path in client or worker (grep of `stdin` in the remote-op, checkout-test, and sidecar folders returns no hit for stdin piping). **[read]**
- **Cancel**: requester abort → scheduler cancels the action → worker `onEnd("cancelled")` → `stop(pid)`: SIGTERM to the process group, then SIGKILL after `cancel.graceMilliseconds = 2000` (`🛰️remote-operation/🧬️schema/🔣️.json` policy; `👷️worker/🟦️.ts:33-38`, `:149`).
- **Interrupt without kill / stop-keeping-state**: not present. Cancel is kill.
- **Longest run**: per operation `seconds` (run 3600, graph 28800, cargo build 14400, default 1800) and `budget.maximumSeconds = 86400` (`policy.budget`). The worker adds `marginSeconds 120`.
- **Size limits**: request ≤ 65536 B (`policy.limits.maximumRequestBytes`), result ≤ 8 MiB, tail ≤ 6000 chars, argument ≤ 1024 chars, ≤ 64 words, ≤ 512 paths, ≤ 64 artifact files of ≤ 1 GiB total. Stream: ≤ 4096 chunks × 16 KiB ≈ 64 MiB per run **[inferred from the two constants]**.

## 3. Delay (constants, not measured)

Key press to first screen, for a session that does not yet exist (start):
- Cut wait: `wait.replicaMilliseconds 8000`, poll `1000` (checkout-test schema). Placement `10000`. Upload `uploadMilliseconds 60000` (checkout-test) / `300000` (offload).
- Queue: `queueMilliseconds 8000` (max 30000). Connect `connectMilliseconds 3000` (max 30000). Fleet status read `3000` (max `10000`).
- Realistic start-to-first-output: roughly 2–20 s from the constants (cut + placement + upload + queue), then the worker's own start.

Once running, output:
- `flush 400 ms + poll 600 ms ≈ 1.0 s` worst-case lag per chunk, plus RPC round trip.
- Heartbeat of state notes: 10 s (`states.heartbeatSeconds`).

Cancel: `grace 2000 ms` worst case, plus the scheduler round trip (not in constants).

Send: **no path**. Any input would be a second `fleet run` op, which means a new upload plus queue plus start: tens of seconds per message at the constants. Not a usable chat or keystroke channel.

## 4. Rights, environment, restart, slot

- **Rights**: the worker runs `input.repo` as the sidecar agent's OS user (the process that runs `repo`). No elevation was found in the read code. **[not verified]** the exact OS user.
- **Environment**: worker's own env, holds markers added, `SEMIO_TEST_FILE_OFFLOAD=never`, language set. Requester env not forwarded (`👷️worker/🟦️.ts:131`).
- **Restart of the worker program**: the spawned pid is recorded in `registry/<nonce>.json` and a watch record (`👷️worker/🟦️.ts:136-149`), and the stop path can find the pid group. Whether a child survives a worker restart is **not verified**; the process is detached (`detached` spawn in the readiness child at `🔁️launcher.ts:10`, a separate path). Treat as unknown.
- **Requester restart**: a record is valid only while `requesterPid` is alive and younger than `maximumAgeSeconds 172800` (`📋️registry/🟦️.ts:19-27`). Losing the requester drops the record from `fleet status`; the worker-side run is not re-attached.
- **Build slot**: only ops in `reservationOperations` take a reserved slot: `cargo build`, `cargo check`, `cargo carried`, `typecheck` (`📐️policy`, `reservationOperations`; `👷️worker/🟦️.ts:136`). `run` and `test-file` are not in that list. A session op would **[inferred]** occupy a concurrency slot of the scheduler for its whole life and its memory budget (`memoryMegabytes` + 1024 headroom) until it ends.

## 5. Options compared

| | Fits existing transport? | Touches a held program? | Notes |
|---|---|---|---|
| Use `fleet run` as is | No: one-shot, no stdin, no attach, no send | No | Only start + stream + kill |
| New catalogue rows for `agent start/stop/list` + a file mailbox for send | Partly: start, output, stop work; send is file polling via replicated checkout, seconds of latency, no interrupt-without-kill | The subcommand is native `repo` code → held by `native` | Ugly; not a clean long-term design |
| One new ssh verb in the fleet gate with a dedicated session channel | Yes, separate transport | The gate program, if it is not under a hold | Smallest and cleanest; avoids the 13-op closed catalogue |

**Smallest change that makes sessions work at all**: a new bidirectional channel (stdin + attach) that the current catalogue model does not have. The existing signed mechanism (Ed25519 headers, nonce, skew) can be reused for it, but the verb/transport itself is new.

## What I read / what I inferred

- Read: `build/🛰️fleet-run/🟦️.ts` (the `typecheck`-only fleet route, not `fleet run`); `build/🚉️land/🛰️remote/🟦️.ts` (land gate port, `typecheck|tests` only); `build/🌐️remote-execution/🚀️offload/🟦️.ts` (partial, large file); `build/🌐️remote-execution/🚀️offload/🛰️remote-operation/` (command, client, worker, registry, policy); `build/🌐️remote-execution/🚀️offload/🔬️checkout-test/` (policy, schema constants); `build/🌐️remote-cache/🛰️fleet/🪪️identity/` (signing, gate, nonce window); `build/🌐️remote-execution/🛰️sidecar/` (folder listing and grep only); `build/⚙️operations/` (catalogue JSON queried; `🟦️.ts` is the build-cache catalogue, not the `fleet run` command); `build/✋️holds/` (holds JSON, holds module, publication hold).
- Not read in depth: the ssh gate program (out of the named folders), the sidecar scheduler, the `🛂️gate` body beyond its types, the `fleet run` argument parser beyond `remoteRunArgumentsV1`, and the `🔩️native` folder (searched for `holds.json`; none found).
- Inferred, not verified: the worker's OS user; child survival across worker restart; slot accounting in the scheduler; whether a native-repo change is blocked only by install or also by publication (publication is refused while `native` and `self-reinstall` are held, per `✋️holds/📤️publication/🟦️.ts:16`).
