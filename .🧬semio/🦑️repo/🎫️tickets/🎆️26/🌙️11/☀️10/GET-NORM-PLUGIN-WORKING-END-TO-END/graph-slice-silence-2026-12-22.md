# Graph slice worker silence (22 December)

## Symptom
`accept-release-norms` died with `the slice worker ended 3 times in a row ... silent: no report within the silence bound` (runs `20261221T222827501Z-50651-9pr4w3`, `20261221T233709900Z-94610-7knv2s`).

## Cause
The shared fleet store `/Volumes/semio-store` is a `hard,nointr` NFS mount of `192.168.178.70`. While that host did not answer, processes blocked in the kernel:

- `ping` had 100 % loss and an uncached `ls` of the mount did not return within 8 s.
- A crash report of a stuck command (`bun-2026-12-22-015943.ips`, pid 58712, which I aborted on purpose) shows the main thread inside `openat`. The path is not in the report.
- The footprint trace of slice worker 5868 shows one event-loop stall of 183 245 ms with almost no CPU, then normal progress. The stalls of workers 29816 and 72948 (gate installed, then no line at all) have the same shape.
- `footprint` and `sample` hung for every pid on the machine. Once the host answered again, `footprint` returned in 84 ms and all 15 orphaned `footprint` processes (hours old) were gone.

The link between the dead host and the stalls is a strong correlation, not a traced call: the exact ungated synchronous call is **not identified** (`sample` hung, `lldb` attach is denied, an fs tracer preload does not reach the service's workers).

`boot-recovery:observe:0/0 · silent for 234 s` in `repo leases status` was a stale lease label, not the awaited resource: the heal itself ran against the real image roster in 50 ms.

## Fixed
- `slice-pool/🟨️.mjs`: after `workerQuietNoticeMilliseconds` of silence the pool probes the store gate from its own thread and names a store that does not answer (en, de). At the silence bound it then refuses with `slice-store-silent` and queues no replacement worker. New messages in `🏡️resident/🧬️schema`; tests and `silent-store.json` (Python SQLite oracle) in `🧪️tests/🤐️slice-silence` (6 pass).
- `📡️sampling/🟦️.ts` `runHostCommandV1`: own timer, SIGKILL, and the promise settles without waiting for the process to end; typed bilingual refusal `commandStuck`. Test `🧪️tests/🪤️stuck-command` (Python `subprocess` oracle, 2 pass).

## Run
Graph plan `repo show targets @semio-tech/semio-tech-play`: `20261222T011309610Z-38389-nqub8k`, exit 0 (store reachable again). The release acceptance itself was not rerun; my earlier attempt `20261222T003715454Z-65565-vlunu5` was cancelled (exit 130, agent restart) after its worker had recovered from a 184 s silence.

## Open
1. The mount stays `hard` on purpose (`CRITICAL` options of the fleet topology). Decide whether workers mount with `intr`, or `soft` for read-only access, so a sleeping server cannot freeze processes.
2. Synchronous store calls outside `storeGateV1` remain possible, and a verdict of `ok` stays valid for 30 s after the server goes away. Moving store reads off the main thread would close the class.
3. Holders of the exclusive `.cache/b/o` and `.cache/b/g` leases stayed idle for minutes and serialised others; whether that was only the store or also a lock-order cycle between the two is not established.
