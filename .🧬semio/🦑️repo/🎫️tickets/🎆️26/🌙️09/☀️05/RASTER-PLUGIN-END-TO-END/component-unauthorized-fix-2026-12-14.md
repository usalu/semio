# Component prototype failed with Unauthorized after a successful build (2026-12-14)

## Cause
The component build itself passed (1081 units, 0 failures). The failure came afterwards, in Nx's `nx:fixed-cache` promotion of the task result, which uploads it to the remote cache.

- The task ran with `NX_SELF_HOSTED_REMOTE_CACHE_SERVER` pointing at the loopback single-flight front (`🧶️nx/🚦️single-flight/🟦️.ts`).
- At the start the fleet cache at `http://192.168.178.70:6094` was unavailable, so the breaker tripped (`[nx-flight] Single-flight is unavailable`).
- After 66 minutes the breaker half-opened and the `/healthz` probe could succeed. The final `PUT /v1/cache/<hash>` (and `/cas/<digest>`) was then forwarded upstream.
- The upstream refused it with 401 (sealed transport or fleet gate: token or write scope not accepted, replay or skew refusal, or a fleet server under development). The front passed every non-5xx upstream answer straight through, so Nx received 401.
- Nx's HTTP remote cache turned the 401 into `Unauthorized: Unauthorized`. The patched `cache.js` `put` then retried 6 times and rethrew, which failed the locally successful task. Only 5xx was absorbed before; 401/403/4xx were not.

I could not read the 401 from the original run (the log only has Nx's rethrown message). The cause above is inferred from the code paths and the log: the loopback token check in the front is per run and cannot expire, and the sealed replay window (`2*skew+1000` ms) applies per request, so it is not a long-task limit.

## Fix
1. Front (`🧶️nx/🚦️single-flight/🟦️.ts`):
   - 401/403 from the cache marks it `denied` for the run. It is announced once (`unavailable`), and no later request goes upstream.
   - A PUT (task or CAS) answered with any 4xx other than 409, or any 5xx, is dropped: Nx gets `200 Stored` and `dropped` is counted.
   - GET/HEAD answered 401/403/5xx is a miss (404). A 404 is still passed through.
2. Nx patch (`⚡️caching/🩹️patches/nx@23.2.0.patch`, `cache.js`): every `remoteCache.retrieve` (2) and `remoteCache.store` (1) is caught. It logs a bilingual line (en/de) and continues locally, so a remote failure never fails a locally successful task or aborts a lookup. Hunk counts were verified.

## Tests
- `🧶️nx/🚦️single-flight/🧪️tests/🟦️.ts` (two new tests, 18 pass):
  - upstream answering 401 and 403 on everything except `/healthz`: PUT gives 200 Stored, GET gives 404, CAS PUT gives 200, CAS GET gives 404, one `unavailable` event, and no further upstream requests;
  - upstream down at start, then back with 401: the final PUT still gives 200.
- `⚡️caching/🩹️patches/🧪️tests/🟦️.ts` (new test, 9 pass): the patched `cache.js` has exactly 3 remote calls, all caught with a bilingual message, and it parses.

`repo test-file` needs the bazel tool, which is not provisioned on this host (`repo tools setup all`). The files were run with `repo tools exec bun -- test ./<file>` instead.

## Not run
The 66-minute task was not re-run. The Nx patch changes the Nx installation hash. The next `repo run` reinstalls Nx, and the resident graph service must be restarted with `repo service host stop` when no other `repo run` is mid-plan.

## Files changed
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-cache/🧶️nx/🚦️single-flight/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-cache/🧶️nx/🚦️single-flight/🧪️tests/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🩹️patches/nx@23.2.0.patch`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🩹️patches/🧪️tests/🟦️.ts`
