# Nx task failed with "Unauthorized: Unauthorized" (remote cache)

## Root cause
- Nx talks to the loopback single-flight front (`remote-cache/nx/single-flight`), which forwards to the fleet cache at `http://192.168.178.70:6094` with this machine's signed identity (`g1-m16`, endpoint and identity from `.cache/f/cache-facts.json` and `.cache/f/identity`).
- The group store marks this origin retired: `/Volumes/semio-store/v1/origins/g1-m16/retired.json` (by `g1-server`, reason: stale-base-write protection; undo with `bun sw-retire.ts g1-m16 undo`).
- The server still answers signed reads (cache-read: 404 miss) but refuses every `cache-write` signature with 401 (`/status` fleet.denied.retired grows by one per write attempt). Reproduced with a signed GET using role `cache-write`: 401.
- The first `cache:true` task finished and Nx PUT its archive. The front passed the upstream 401 straight through (`put` and `blob` only degraded status >= 500), so Nx reported the task as failed. The earlier `[nx-flight] Single-flight is unavailable` line was the claim call being refused with the same 401.
- Direct runs never touch the cache tier, hence they pass.

## Fix (clean degradation)
`remote-cache/nx/single-flight/` (typescript): an upstream 401 or 403 on a read, task archive upload or blob transfer is now a local miss (reads 404, uploads 200 counted as `dropped`) and reports one bilingual `refused` notice (en/de) with the HTTP status. A cache tier that refuses a machine can no longer fail a task.

## Not changed (needs an operator decision)
The machine stays retired for writes until `g1-m16` is un-retired (command above, on the group server). That is deliberate server policy, not a token or replay bug: no nonce reuse or token selection error was found.

## Tests
- New JSON cases: `single-flight/tests/refusal/cases.json` (folder `🧪️tests/🧫️refusal/🔣️.json`), 6 cases (401/403 x archive read/upload, blob read/upload); each asserts the independent oracle (a raw fetch to the upstream returns the refusal), the degraded status, and exactly one notice.
- `bun test` of `single-flight/🧪️tests/🟦️.ts`: 21 pass, 1 skip, 0 fail.
