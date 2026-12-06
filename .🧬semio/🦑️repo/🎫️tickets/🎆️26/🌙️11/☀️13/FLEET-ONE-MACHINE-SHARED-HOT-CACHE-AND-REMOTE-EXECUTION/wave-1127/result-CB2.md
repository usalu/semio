ready to land: CB2 (/Users/ueli/semio-wave-sp/1205/CB2/a, 12 files, after CB1,N5f, precheck OK, queued)

# CB2: what holds the cache-host request slots

## Root cause
- Claim `await` long polls (up to 20 s each, up to 4096 waiters) shared the slot pool with ~20 ms lookups. They were the long holders.
- The peer read-through is inactive on this host (hits/misses 0). It would have held a slot up to 4 s per miss, and a refused body was drained inside the slot.
- Clients had no honoured backoff. `getResult` marked the host down on a 503, the uploader kept sending blobs, and `retryJobV1` had no jitter.
- The log shows storm waves of 10k to 126k refusals per minute while the event loop stalled at most 270 s per hour. The storm was retry amplification, not stalls.

## Fix
- Three admission lanes (work / transfer / wait), ceilings sized from the measured file budget (`remoteCacheCeilingsV1`).
- Slot lease: the slot is released across the peer read-through and before the body drain; the drain is time-capped.
- AIMD adaptive limit driven by event-loop lag (only when `maximumConcurrentRequests` is unset).
- Hold gauge by request kind in `/status` `admission` (schema-first: admission Policy, `remote-cache.json`).
- Client: shared busy-until stamp file. Lookups are shed without a request, transfers wait within a 15 s budget. Jitter spreads upward by 50 %. The uploader stops blobs after the first non-stored verdict, defers jobs when busy, and `retryJobV1` has jitter.

## Before / after (load bench)
| | before | after |
|---|---|---|
| refused | 78.5 % | 5.1 % |
| lookups served | 4 of 5724 | 3844 |
| uploads stored | 7 | 806 |
| p99 | n/a | 152 ms |
| claim-wait hold mean | shared pool | 2005 ms, own lane |

## Proof
- Admission tests 10 pass (seeded Python oracle); server + busy tests 22 pass; other regression files pass per file.
- tsc 0 errors over the 8 TS files. Precheck prints `CB2 OK`. Queued atomically.

## Not done / caveats
- Graph-state exchange client untouched.
- The CB1 content client still has its own hint code.
- Sealed requests are classified by the outer path.
- HR1b conflicts with CB1/CB2 (old `ceiling`/`entry` region, status literal line); it needs a restage after CB1.
- `repo stage chain` (ST1) not run.
- Storm-time hold times could not be measured after the fact; verify after landing via `/status` `admission`.
