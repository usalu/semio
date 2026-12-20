# Cache client keep-alive pool and local relay (2026-12-19, g1-server)

Roots: `BUILD` = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build`, `KA` = `BUILD/🌐️remote-cache/🔌️keep-alive`, `RELAY` = `KA/🚇️relay`. Follows `cache-multicore.md` section 6 item 1 (client connection reuse).

## 1. Design

| Piece | Decision | Why |
|---|---|---|
| Transport | One `fetch`-shaped pool per process, `createKeepAliveFetchV1` / `sharedKeepAliveFetchV1` (`KA/🟦️.ts`), over `node:http`/`node:https` keep-alive sockets (built-ins of Bun and Node, no dependency). The repo's HTTP client interface stays the runtime-neutral `fetch` signature every cache client already takes. | Bun's `fetch` reconnects per request; `node:http` held 300 connections for 300 workers (cache-multicore.md section 5). |
| Bound | At most `maximumSocketsPerOrigin` = 128 requests (= sockets) in flight per origin, first come first served queue in the client, a queued request is aborted by its signal. | Measured: Bun's `http.Agent` ignores `maxSockets` (100 connections for 100 parallel requests with `maxSockets` 8), so the bound is ours. 64 capped throughput at the live cache's latency (p50 490 ms, 474 rps); 300 (no bound) brought the reconnect bursts back (p99 3.4 s); 128 gave p99 1.16 s, max 1.9 s, 728 rps. |
| Bodies | Small unread bodies (up to 256 KiB) are drained so the socket is reused, larger ones close it; an abort closes the socket and errors the body with the signal's reason; streamed request bodies with back-pressure; a stale reused socket (server closed it meanwhile) is retried once for idempotent methods with a replayable body, only when the socket really was reused. | Correctness of connection reuse without hanging bodies. |
| HTTP/2 | Not used. | The cache is `Bun.serve` over HTTP/1.1; a pool of 128 sockets is below its admission ceiling (614). |
| Short-lived processes | A relay in the long-lived agent sidecar (`startCacheRelayV1`, wired in `BUILD/🌐️remote-execution/🛰️sidecar/👷️agent/🟦️.ts`) on a local socket (Unix socket in the temporary folder, named pipe on Windows; name from user and root hash, path at most 100 characters). Short-lived clients (`shortLived: true`: unit-cache wrapper fleet client, offload session, admission, health probe) send their own signed request to it and it forwards over its one pool (128 sockets), streaming both ways. | A wrapper per rustc unit cannot keep a pool. The signature binds method, path and body, not the connection, so the relay forwards bytes untouched and holds no key. |
| Relay safety | Serves only the origins of the fleet facts (candidates, selected endpoint, selected execution) and answers 421 otherwise; socket mode 0600; an upstream failure closes the client connection (as a direct call fails). | Not an open proxy. |
| Fallback | No socket, refused connection or 421: the same request goes direct through the pool at once, a failing relay is not asked again for 5 s. `SEMIO_CACHE_RELAY=off` disables the relay. The agent process itself never uses its own relay. | The relay is an optimisation, never a dependency. |
| Hand-over | A successor binds over the file; a predecessor's stop removes the file, so every relay rebinds within 2 s when its file vanished. | libuv unlinks the path on close. |

Callers that now default to the pool: `remoteCacheFetchV1` (base transport: all cache, scheduler, graph, worker and sidecar callers), `httpRemoteExecutionContentV1` (scheduler and worker content, offload content), `fleetSignedFetchV1`, `createSealedFetchV1`, the unit-cache `createFleetClientV1`. Short-lived (relay) callers: `fleetClientV1` and `⚙️core.ts` (wrapper), offload transport and health probe, offload admission.

## 2. Schema, vectors, oracle, tests

- Schema `KA/🧬️schema/🔣️.json` (EN and DE): pool and relay numbers (single source for code).
- Vectors `KA/🧪️tests/🔣️.json`: 16 `wire` cases (method, target, headers, body of 0 B to 5 MiB, stream with and without length, 204, 404, 503 and 507 with retry-after, 3 MiB answer), 6 `reuse` cases (exact or bounded connection counts), 5 `relayPaths`.
- Independent oracle `KA/🧪️tests/🐍️.py`: an HTTP/1.1 server in the Python standard library (no shared code) that parses every request, hashes the body, counts accepted connections, and computes the socket names with `hashlib`. Third-party comparison: every wire vector is also sent with Bun's own `fetch`; status, headers, body and what the Python server saw must be identical.
- `KA/🧪️tests/🟦️.ts` (7 pass), `RELAY/🧪️tests/🟦️.ts` (7 pass: names equal the Python model, untouched forwarding of GET/HEAD/DELETE/3 MB PUT/3 MiB GET, 421 and direct fallback, relay gone, successor takeover and rebind, cache down closes the connection, transport selection, and 120 one-request processes: 120 connections direct, at most 16 through the relay), `KA/🧪️tests/📈️load/🟦️.ts` (300 workers = 3 processes x 100).
- Existing suites: content retry 12 of 13 (the one failure is the known `completed requests release deadline links` failure, identical at HEAD), jitter, refusal-reason, sealed (12), offload cache-health (40 with the fleet tests), unit-cache fleet end to end (passes alone; fails under load 60 on its timing-based breaker count, not related). Registry tests fail on `scope.workspace` (not touched by this change).

## 3. Measurements

300-way load test, loopback, 3 client processes x 100 workers, 6 s (machine at load 60):

| client | requests | connections at the server | p50 | p95 | p99 | max |
|---|---|---|---|---|---|---|
| keep-alive pool | 50 334 to 77 172 | 300 to 384 (bounded by the pool) | 11 to 17 ms | 87 to 123 ms | 166 to 280 ms | 704 to 892 ms |
| Bun `fetch` | 38 308 to 69 542 | 1 841 to 1 866 | 6 to 7 ms | 109 to 329 ms | 389 to 484 ms | 693 to 715 ms |

Live coordinator, `cache-fleet-load.ts 300 30` (one process, 300 workers, signed, cache loaded by the fleet, client machine at load 61):

| pool bound | p50 | p95 | p99 | max | rps |
|---|---|---|---|---|---|
| 64 | 490 ms | 1.5 s | 2.7 s | 6.9 s | 474 |
| 128 (shipped) | 390 ms | 790 ms | 1.16 s | 1.9 s | 728 |
| 300 | 305 ms | 820 ms | 3.4 s | 4.2 s | 788 |
| Bun `fetch` (cache-multicore.md) | 100 ms | 1.1 to 4.2 s | 8.6 to 9.3 s | 10.9 s | |

p99 fell from 8.6 to 9.3 s to 1.2 s and max from 10.9 s to 1.9 s; p50 rose because 300 workers share 128 sockets and the client machine is CPU starved (load 61): the wait is the client's own queue, not a refused SYN. The server's load profile in the same minutes: reads p99 100 ms, 0 queued, health p99 below 1 ms.

## 4. Delivery

- Promoted with `SEMIO_REPO_SEAL=promote ... repo doctor --only=tools --language=en` 22:21Z (bound 64) and 22:47Z (bound 128, after promotion-lock contention with other agents); workers: `repo fleet collect --all --what=implementation --no-wait` at 22:21Z, 22:41Z and 22:48Z.
- The agent sidecar on this machine picked the code up and logged `cache relay: serving the wrappers of this machine on <socket>`; the socket is present and held open.
- Not done / next: the uploader (`📤️uploader`) and nx single-flight keep the pool without the relay (they are long-lived); the fleet-wide effect on `timeout` refusals of workers is to be read from the worker metric rings once all workers run the new agent code.
