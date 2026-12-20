# Cache scale-out: signature verification on worker threads (2026-12-19, g1-server)

Roots: `BUILD` = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build`, `RC` = `BUILD/🌐️remote-cache`, `ID` = `RC/🛰️fleet/🪪️identity`, `POOL` = `ID/🧵️signature-pool`.
Follows `cache-503-fleet-load.md` section 6, item 1. Raw data (deleted with the ticket's `🗑️generated`): `🗑️generated/multicore/`. Ticket scripts: `multicore-bench-server.ts` / `multicore-bench-client.ts` / `multicore-ab.sh` (isolated real server, signed clients, main-thread CPU per request), `multicore-live-hammer.sh`, `multicore-status.ts` (live `GET /status`), `multicore-vectors.ts` (generator of the vectors), `multicore-reuseport-probe.ts`, `multicore-tcp-*` (tail probes), `multicore-promote.sh`.

## 1. Decision: threads for the pure work, not processes for the port

| Design | Verdict | Why |
|---|---|---|
| (a) Ed25519 verification on a pool of worker threads | **built** | The check is a pure function of (public key, signed text, signature). Nothing is shared: registry, clock, nonce window and admission stay on the event loop, so there is no cross-process state to make safe and the hand-over (new process listens, old drains, each with its own pool) is untouched. It removes 26 to 50 % of the main thread's CPU in the profile of the real server. |
| (b) Several serving processes on one port (`SO_REUSEPORT`) with shared nonce window, admission and store index | **rejected for this host** | Measured on the coordinator (`multicore-reuseport-probe.ts`): three `Bun.serve` listeners with `reusePort` on one port, 300 new connections: `[0,0,300]`. Darwin hands every new connection to the newest listener, the kernel does not spread them (the hand-over relies on exactly this). A second process would get no traffic. A front acceptor that proxies would add a hop (a copy of every body, 40 % of the traffic are PUTs) that costs more than the verification it saves, and the store index, claims, provenance and the counter ledger are single-owner by design. Linux would spread connections, so this stays the next design if the coordinator ever moves, but it needs the state split first (one writer for mutations, readers for `GET`/`HEAD` of `cas/<digest>`). |
| (c) Batch verification (one multi-scalar check for many signatures) | not available | `node:crypto` has no batch verify; a pure-JS batch would be slower than BoringSSL one by one. The pool batches the messages between threads instead, which is where the cost of a thread hop is shared. |

## 2. What was built (schema first, vectors plus independent oracle)

- `POOL/🧬️schema/🔣️.json`: the policy (`coresPerWorker` 4, 1 to 4 workers, `batchLimit` 64, `inFlightPerWorker` 2, `maximumPending` 16 384, `keyCacheLimit` 4 096), the vector shape and the numbers of the hammer test (EN and DE description).
- `POOL/🟦️.ts`: `createFleetSignaturePoolV1` (workers by cores: 10 cores give 3), `createFleetInlineSignatureCheckerV1`, `fleetSignatureWorkersOfMachineV1`. Adaptive batching: an idle worker takes what waits at once (one item when the server is quiet, no added wait), a busy worker lets the queue grow and takes up to 64 items with its next message. A worker answers only after it said `ready`; until then, when none started, when all died and beyond `maximumPending` the calling thread checks inline (a dead worker's batch is checked again inline; a verdict is never `true` by default). Workers are `unref`ed and the worker code is the same module (`isMainThread`), so it is inside the closure the sidecar watches and bundles.
- `ID/🟦️.ts`: `createFleetVerifierV1({signatures})`; the signature step is `await signatures.check(key, stringToSign, signature)`, inline by default (every existing caller and test is unchanged).
- `RC/🖥️server/🟦️.ts`: a pool per server (`signatureWorkers` option, default by cores, 0 = inline), closed in `stop()` and on a failed start; `GET /status` `fleet.signatures` = `{workers, batches, items, inline, largestBatch}` (added to `BUILD/🏃️execution/🧬️schema/🌐️remote-cache.json`, optional). No sidecar change: the sidecar's server gets the default.
- Not wired: the execution scheduler's verifier (gRPC) still checks inline; one line (`signatures`) when its profile asks for it.

## 3. Tests

| Test | Vectors | Independent oracle | Result |
|---|---|---|---|
| `POOL/🧪️tests/🟦️.ts` pool, inline and model agree | `🔣️.json`: RFC 8032 section 7.1 tests 1 and 2, a real request text, 8 mutations (one character, other key, flipped bit in R and in S, S plus the group order, 63 byte and empty and non-base64url signature), non-ASCII and 5 000 character messages | `🐍️.py`: Ed25519 verification of RFC 8032 section 5.1.7 in plain Python integers (no library, no shared key encoding); it also confirms the two RFC vectors | pass |
| same file, 240 seeded mutations | generated per run | same Python model | pass (pool equals model on every case) |
| same file, batching, overflow, close, start, workers by cores, verifier | burst of 3 000 (batches fewer than items, largest batch 1 < n <= 64, one lone item is a batch of 1), `maximumPending` 4 (inline > 0, same verdicts), `close()` with pending items, inline while starting, verifier refusal reasons with and without pool equal (`good`, `replay`, `bad-signature` twice, denied counts) | counts and equality with inline | 7 pass in total |
| `RC/🖥️server/🧪️tests/🧵️signature-hammer/🟦️.ts` (+ `client.ts`) | the 300-way hammer: 3 client processes with 100 requests in flight each (`Hammer` in the schema), signed HEAD/GET misses inline and pooled, and a real mix (PUT of 1 KiB to 256 KiB blobs, GET/HEAD hits) pooled, against the real server over loopback | measured by the clients; status names the workers; event-loop CPU per request pooled below 0.85 of inline | pass; numbers below |

Existing suites run: `ID/🧪️tests` 10, `ID/🪟️nonce-window` 3, `ID/🛂️gate` 1 (13 pass), `RC/🖥️server/🧪️tests/🔐️access` 9 pass. `tsc --strict` on the new and touched files: no error in them (two pre-existing errors in other agents' files). `repo typecheck --no-importers` was cancelled twice by the promotion of a live tree that imports a file not there yet (another agent's `♻️restore`), so `node_modules/.bin/tsc` was used.

## 4. Measurements

Isolated real server (`multicore-bench-server.ts`, 4 machines, 3 client processes x 100 in flight, signed `HEAD`/`GET` of missing digests, machine at load 60 to 85 on 10 cores). Main thread CPU per request (`process.threadCpuUsage`, so contention on the machine does not enter):

| | requests | event loop CPU per request | whole process CPU per request |
|---|---|---|---|
| inline (0 workers) | 22 320 / 24 846 / 12 080 | 101 / 102 / 97 us | 125 to 127 us |
| pool (3 workers) | 45 964 / 33 235 / 18 884 / 49 924 | 56 / 55 / 56 / 54 us | 125 to 128 us |
| pool, real mix (PUT 1 KiB to 256 KiB, GET/HEAD hits) | 7 471 / 25 640 | 144 / 153 us | 487 us |

So the event loop does **45 % less per request** and the same total CPU moved to the workers (the single core ceiling of this synthetic path goes from about 9 900 to 18 000 requests per second). The profile of the inline run (`bun --cpu-prof`): native `verify` 7.9 s of the 14 s busy (57 %); after: `postMessage` 3 %, `verify` of the JS wrapper 2.7 %, the rest is `Response`, store reads, `join`, `stat`.

Live (coordinator, promoted 21:22Z, cache hand-over pid 76088 at 21:22:03Z, no downtime): `GET /status` `fleet.signatures` = `workers 3, inline 0, largestBatch 64`, about 3 800 signatures per second at the moment of sampling in batches of 2 to 5 on average (no queue builds at 1 500 to 2 500 requests per second). An earlier process (pid 4173, 20:50Z, then 19174) had already picked up the pool from the live tree before the status field existed.

Organic load profile (`grep "load profile" .cache/f/sidecars/build-cache.log`, in-handler time, edges 50/100/200/500/1000 ms):

| window | minutes | requests per second (median, max) | read p95 / p99 (median) | write p95 / p99 (median) | max read / write (median) |
|---|---|---|---|---|---|
| before the pool 20:20 to 20:50Z | 30 | 1 483, 2 260 | 200 / 500 ms | 200 / 500 ms | 1 836 / 3 480 ms |
| pool live 20:51 to 21:22Z | 30 | 1 489, 3 717 | 100 / 500 ms | 200 / 500 ms | 1 653 / 3 374 ms |
| final code 21:23Z on | 13 | 1 455, 2 214 | 200 / 500 ms | 200 / 500 ms | 1 621 / 3 263 ms |

The in-handler tail did not move: at 1 500 requests per second the event loop was not the limit (the "87 % of a core" reading was a peak); the 500 ms p99 and the 1.6 s and 3.3 s maxima of reads and writes are disk and queue time on a volume at load 60 to 85, not CPU. The hammer minutes (21:25 to 21:27Z, 300 in flight on top of the organic 1 500 per second) kept the same in-handler p99 bucket (500 ms), no 503, no refusal.

## 5. The 300-way client tail (target p99 < 500 ms): not met, and why it is not the cache

`cache-fleet-load.ts 300 30` against the live cache from this machine, pool live: p50 100 ms (before: 430 to 500 ms), p95 1.1 to 4.2 s, p99 8.6 to 9.3 s, max 10.9 s. `multicore-live-hammer.sh` (3 processes x 100): p50 37 to 47 ms, p95 130 to 210 ms, p99 3.1 to 6.4 s, clusters in which all 100 in-flight requests of a client finish in the same millisecond after 3 to 9 s, while the client loop lag is under 630 ms and a separate unsigned `/healthz` probe sees p50 12 ms and max 2.0 s. The loop lag of the isolated server in the same shape was under 550 ms and still the clients saw 2 to 4 s clusters. So the stalls are neither the server's event loop nor the client's.

Reproduced without any cache code (`multicore-tcp-probe-*`, same machine, 300 in flight over loopback, response 404, nothing else):

| server | clients | connections for 300 workers | p50 / p99 / max |
|---|---|---|---|
| `Bun.serve` | Bun `fetch` x 3 processes | 548 | 2 to 6 ms / 131 to 5 769 ms / 6.8 s |
| `Bun.serve` (200 instead of 404) | Bun `fetch` | 3 736 | 4 to 5 ms / 196 to 227 ms / 650 ms |
| `Bun.serve` | `node:http` keep-alive agent | **300** | 8 to 9 ms / 92 to 103 ms / 2.2 to 3.2 s |
| `node:http` (backlog 1 024) | Bun `fetch` | 1 398, `ConnectionRefused` thrown | 5 ms / 236 to 259 ms / 3.5 s |

Bun's client reconnects instead of reusing (more connections than workers); on macOS the listen queue is capped by `kern.ipc.somaxconn` = 128 (system wide, not ours to raise), a burst of reconnects overflows it and the refused or dropped SYN costs the client one second per retry (1, 3, 7 s, the shape of the tails). With a keep-alive client the same server answers p99 about 100 ms. This is also why a cache that keeps its event loop free helps less than hoped at the client: the part of the tail the cache owns (accept, queueing, CPU) is now small, the rest is the transport of the client. The hammer therefore cannot show p99 < 500 ms with `fetch` from a machine at load 80; the in-handler p99 stays at its 500 ms bucket under the hammer and the main thread has headroom (about 45 % of the former per-request cost).

## 6. Open (measured, not done)

1. **Client connection reuse** (largest lever on the tail now): the offload and cache clients use Bun `fetch`; a client with its own pool of keep-alive connections (as `node:http` showed: 300 connections for 300 workers, p99 about 100 ms) removes the reconnect bursts, and `Bun.serve` offers no backlog option while `somaxconn` is 128 on the coordinator. Next step: measure the probe above with the real cache client in `RE/🗄️content` and give it a pool.
2. **Disk-bound tail**: writes max 3.3 s and reads max 1.6 s at 1 500 requests per second are I/O of the store on a loaded volume; separate ticket (store write path), not CPU.
3. The scheduler verifier can take the same pool (`signatures`), one line, when its profile shows it.
4. The multi-process port sharing of section 1 (b) once the coordinator runs Linux (the vectors, the pool and the `/status` evidence stay valid; the nonce window would be partitioned by nonce hash and the store index single-writer).
5. `RC/🧪️tests/🟦️.ts` (CLI serve) tests time out at the default 5 s under the current load (not mine; see results in section 7).

## 7. Delivery

Promoted three times with `SEMIO_REPO_SEAL=promote env -u ... repo doctor --only=tools --language=en` through `multicore-promote.sh` (21:15:59Z; 21:22:11Z after a lock contention; 21:53:00Z, sealed snapshot 39d0f4b4e9fd, the final bytes); the cache handed over by its own restart at 21:22:03Z (pid 76088, health answered throughout). No Rust change; no worker (fleet collect) rollout needed: the pool is server-side only.
