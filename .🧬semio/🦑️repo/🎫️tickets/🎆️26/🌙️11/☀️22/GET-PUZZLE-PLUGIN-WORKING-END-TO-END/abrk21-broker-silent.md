# Broker silent at the wasm-bindgen post-link step

## Root cause
The broker was alive and nothing held the lease. The lease request itself failed at once, and the broker hid the failure.

1. `withArtifactCompilerAdmissionV1` wired `postLinkExclusive` to `acquireQueuedResourceLease({ signal: AbortSignal.any([gone, input.control.signal]), control: input.control })`.
2. The lease layer (`🔒️leases/🟦️.ts`, line 91) rejects any call whose `control.signal` is not the exact `signal`: "Original lease signal identity required". A merged signal never equals the control's signal, so the call threw on every request.
3. The broker swallowed the error with `.catch(() => undefined)`, and `if (release === undefined) return;` left the socket open and silent. The Rust wrapper then reported "broker silent for 180s" five times.
4. Any post-link tool at or above `exclusiveFromMegabytes` (4096 MB) hits this path. The wasm-bindgen of the puzzle component is about 7 GB, so every run died here after about 95 to 100 minutes of compiling. Memory budgets and lock ordering were not involved: the lease is a plain file lock, and it is requested before any capacity growth.

My first answer (lease wait without heartbeats) was wrong about the cause. I kept the heartbeat because a lease wait that is really contended must not be silent either.

## Fixes
`🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/`:
- `🏗️artifact/🟦️.ts`: new exported `acquirePostLinkLeaseV1(directory, control, gone, acquire)`. It takes the lease on exactly `control.signal` and `control`, and races the broker's own "request ended" signal against it. A lease that arrives after the request ended is released at once. `withArtifactCompilerAdmissionV1` uses it.
- `🟦️.ts` (broker):
  - Heartbeat `verdict(socket,false)` every `bounds.heartbeatMilliseconds` while waiting for the lease (kept from the first fix).
  - A failed lease is now logged (`[admission] <message>`) and closes the connection, instead of leaving the socket open and silent. The wrapper retries and then fails fast with its "broker does not accept connections" notice.

## Tests (`🛠️post-link/🧪️tests/🟦️.ts`)
- "a post-link tool that waits for the machine-wide lease is told so every heartbeat, never left in silence".
- "the post-link lease is taken on the exact signal and control of the build, and a request that ended gives a late lease straight back". It asserts `signal === control.signal`, `control === control`, resource `post-link-exclusive`, mode `exclusive`, and the release of a late lease.
- "a post-link tool whose lease fails is answered by a closed connection, never by silence".

Result: `repo test-file` on the file passes 11 of 11. Earlier probes on the old code showed that a real lease with no control is admitted at once, even with other exclusive leases held in the process. That is how the missing control identity was isolated.

## To take effect
The broker runs inside the sealed `repo` implementation. `repo test-file` reported: "The live tree has changes that are not promoted ... They reach no command until a landing or SEMIO_REPO_SEAL=promote promotes them." Rerun the browser build with `SEMIO_REPO_SEAL=promote`, or after a landing. No Rust change, so `repo run repo-mcp:install` is not needed.
