# Held cache refusal failed Nx tasks (2026-12-13)

## Root cause
Nx talks to the loopback single-flight front (`remote-cache/nx/single-flight`). Its PUT paths (`put` for `/v1/cache/<hash>`, `blob` for `/cas/<digest>`) passed every upstream answer below 500 through. The fleet fetch wrapper answers a write of a retired machine with the synthetic `401 Held back after a refused credential` (`heldCacheRefusalResponseV1`, cause `retired`). The 401 reached Nx, which throws `Unauthorized: <body>` and fails the task (`support:prototype`, `describe-rs build:prototype`). The signing proxy and the cargo unit-cache already degrade; they were not the cause. 5xx was already mapped to "Stored", 4xx auth was not.

## Fix (right layer: the front, the only place that turns cache answers into Nx answers)
- Upstream 401/403 on a write (`put`, `blob` PUT) is answered `200 Stored` and counted as `dropped`: not shared, never a failure.
- `blob` GET/HEAD with 401/403 is answered as a plain miss (404).
- After a refusal, writes are skipped without any upstream call for the breaker window (a retired machine stops attempting writes); reads still go upstream.
- One bilingual notice per window, new event `refused` (en/de, with endpoint and cause) in `schema/policy.json` Messages; `report` prints it via `nxFlightTextV1` as before.

## Files changed
- remote-cache/nx/single-flight/ (source `.ts`), `schema/` (Messages `refused`), `tests/` (new test), all under `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-cache/🧶️nx/🚦️single-flight/`.
- Backups: `🗑️generated/flight67-backup/cache-refusal/`.

## Tests
`bun test` single-flight tests: 16 pass, 1 skip, 0 fail (incl. the new held-write test: PUT and blob PUT answer 200, blob read is 404, one notice with cause retired, a single upstream PUT, texts in en and de). Neighbouring tests (slot-settle, signing-proxy, refusal) were run too.
