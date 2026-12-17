# Unit spool pinned 24.9 GiB behind a retired identity

## Root cause
- The fleet client mapped every 401/403 write answer to the verdict `busy` (a refusal that can pass). The uploader turned `busy` into `retry`, rewrote the job with back-off and kept it for up to `maximumJobAgeMilliseconds` (24 h). `g1-m16` is retired for writes, so no job could ever drain.
- Queuing never looked at the refusal (`upload` only reflected the configured access), so every compile and local hit kept adding jobs (23249) up to the spool bound.
- The drainer pinned the host-store objects of up to `pinMaximumJobs` (16384) jobs with no byte bound: 24.91 GiB pinned in a 15.25 GiB store. Nothing could be evicted, free disk fell below the hard reserve.
- The disk warden's host back-off (`diskHostFutileUntilV1`) only grew while free space was at or above the hard mark. Below it every futile reclaim restarted at the base delay, so 166 futile scans ran, each reserving ~1 GiB, which starved the graph read.

## Fix
1. Refused upload ends the spool. Client verdict `denied` (401/403). The uploader outcome `denied` ends the whole spool at once: all jobs and spill objects go, pin released, nothing retried, one bilingual `upload-denied` event plus counter, no jobs resurrected by in-flight uploads. The identity gets a `write-denied` stamp (policy `layout.writeDenied`, `breaker.writeDeniedMilliseconds` 1 h); `readFleetSettingsV1().upload` is false for that identity while it holds, so nothing is queued; after the window one upload probes again. Other identities are unaffected.
2. Pin bounded by the cap. `pinCasV1(..., limitBytes)` pins only the oldest prefix whose present objects stay within the bound; the uploader passes the effective cap of the store (`casPartitionPolicyForV1(...).capBytes`).
3. Warden back-off. `diskHostFutileUntilV1` no longer exempts the hard emergency: while free space does not decline since the last futile pass, the delay doubles up to the soft cooldown at any level; a decline, inode pressure or a pending request still resets it. Input field `hard` removed.

## Changed files (under `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/`)
- `⚡️caching/🦀️cargo/🗃️unit-cache/🛰️fleet/📡️client/🟦️.ts` (verdict, write-denied stamp, settings)
- `⚡️caching/🦀️cargo/🗃️unit-cache/🛰️fleet/🧬️schema/🔣️.json` (layout and breaker entries)
- `⚡️caching/🦀️cargo/🗃️unit-cache/🛰️fleet/📤️uploader/🟦️.ts`
- `🏗️build/🗄️cas/📌️pins/🟦️.ts`
- `🏗️build/🌡️host-capacity/🧹️disk-watermark/🎛️controller/🟦️.ts`
- Tests: `📤️uploader/🧪️tests/🚫️denied/{🟦️.ts,🔣️.json}` (new), `📌️pins/🧪️tests/🚧️bounded/{🟦️.ts,🔣️.json,🐍️.py}` (new, independent python prefix-sum oracle), `🧹️disk-watermark/🧪️tests/{💽️host-backoff.test.ts,🧫️fixtures/💽️host-backoff.json,🧬️schema/💽️host-backoff.json}` (oracle and fixture updated; the old `hard` case now expects 301000).

## Evidence
All three tests failed before the change (denied: hung retrying; bounded: all digests kept; backoff: 16000 instead of 301000), then pass.
- uploader `🧪️tests/🟦️.ts` plus fleet `🧪️tests/🟦️.ts`: 35 pass, 0 fail; new denied test: 2 pass (401, 403).
- client tests (busy, outage, deadline): 9 pass. disk-watermark dir: 12 pass. pins bounded: pass.
- Unrelated: `📌️pins/🧪️tests/🟦️.ts` "pid and creation time" fails on a legacy pin fixture (`requireProcessIdentityV1` rejects it); readers untouched by this change.
- Not done: no promotion, no repo run/graph commands, the running uploader (pid 15150, killed earlier by you) and warden pick the change up on their next start.
