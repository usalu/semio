# NUD result (12/11): re-kick stale workers + backoff re-check on source change

## Mechanisms found
- Boot-stage directed restart: a file `supervisor-restart.json` in the origin folder of the store (`🛟️supervisor/🟦️.ts` DirectiveV1; polled every 5 s by that worker's boot stage, a sequence runs once, outcome in `supervisor-outcome.json`). The store is NFS-mounted from g1-server on every worker, so the server can write it for any origin. g1-server used it for seq 12 at 09:58.
- SSH mesh verb `restart-replica` (healer sidecar already calls it for peers with stale attestations; roster only covers m01 m03 m05 m06 m08 m12 m14 m15; m06 was restarted by the healer 12/11 ~12:00). `adopt-code` streams a sealed code snapshot.
- `repo fleet` has only status/hostname/broken/schedule/run/collect; no restart subcommand. `fleet collect` is disk-only.

## Done
- Retry trigger: `readySourceRetryV1` (`📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🟦️.ts`) retried early on a changed replicated tree only for `source-transient` failures. Now also for codes in schema policy `sourceChangeRetryCodes` (`stage-failed`, `stale-launcher`), no sooner than `sourceChangeRetryFloorMilliseconds` (120 s) after the failure so a constantly changing tree cannot spin a heavy stage; never later than the back-off; the decision polls every 5 s (new `readyTreeRetriesV1`). Other codes (disk, memory, provider-missing, ...) keep their back-off.
- Python oracle `🧪️tests/🧱️source-transient/🐍️.py` updated; test extended (codes source-transient, stage-failed, stale-launcher, disk-short; decision cases incl. floor and poll).
- Prepared `nud/restart-workers.sh <origin>...` (writes the directive, sequence = epoch seconds).

## Verified by
- `repo test-file .../🧱️source-transient/🟦️.ts`: 4 pass / 0 fail (also against the independent Python implementation).

## Not done
- Directed restarts NOT sent yet: per coordinator, they wait for IN3 to land REP's install (retired origins skip apply; a restart now would run the same daemon). After the install: `nud/restart-workers.sh g1-m02 g1-m07 g1-m08 g1-m10 g1-m11 g1-m14 g1-m15 g1-m16 g1-m18 g1-m06 g1-m17` (m17 is mid catch-up of 65k events; restart is warm but optional), then check `supervisor-outcome.json` per origin and `repo fleet status`.
- Not verified: that workers' installed boot programs poll the directive (only g1-server proven); m07 is not in the mesh roster so the directive is its only path. The ready sidecar picks up the new retry rule only after the worker's own restart (TS change, no native install).
- Retirements left as they are (per coordinator).
