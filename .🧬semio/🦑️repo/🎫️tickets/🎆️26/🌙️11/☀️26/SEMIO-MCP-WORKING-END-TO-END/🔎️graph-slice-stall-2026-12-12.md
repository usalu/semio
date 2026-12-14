# Graph slice stall (run 20261212T182105600Z-72506-k5ahs1)

## Symptom
`repo run @semio-tech/framework-os-mcp-rs:build` ran 8000+ s. Host capacity granted 2103 MB, then the slice worker reported nothing for ~7876 s (3919 notice lines). Afterwards the service exited (reload, then adopted x3) and the run failed with exit 1.

## Root cause
- A slice worker (child process of the graph service) that is alive but silent had no deadline anywhere.
  - `watchLife` in the slice pool only tests that the pid exists.
  - `workerQuietNoticeMilliseconds` (30 s) in `resident/service/host/mjs` only sets a notice text ("has reported nothing for N s ... keeps this plan"); it never ends anything.
  - The service keeps sending typed progress (keepalive) to the client, so the client-side `planSilenceMilliseconds` (120 s) and the start stall/ceiling bounds never fire: the service looks alive, so the request waits forever.
  - Own holds (growth wait, plan hold, parked) are bounded, but a worker stopped by the host warden (foreign SIGSTOP) or hung had no bound.
- The "adopted"/"reload" exits are a consequence: the stalled plan kept the old service busy, so the new service found an incumbent (`service.start()` throws code "running", recorded as reason "adopted", exit 0) while the old one was handed over ("reload"). The client already bounds this: `HOST_LOST_START_RESTARTS_V1` = 3 starts with growing 5 s pauses, then ends as `lost` (that is the observed "1 of 3" and exit 1). It never looped forever; the 8000 s were the silent worker. No client change was made: with a bounded silent worker the incumbent drains and the successor answers.

## Fix
- Policy `sliceSilence.milliseconds` = 600000 (schema `resident/schema`).
- `sliceSilentV1` (pure, quiet module) decides whether a worker is silent past the bound.
- In `runWorker` of the slice pool: `observedAt` is refreshed by every worker progress message; the guard tick (`watchSilence`) ends a worker that is silent past the bound, unless this service itself holds it (own holds, growth, settling), in which case the clock restarts. The worker is ended via `finish`, the load is requeued as a restart (`code: "slice-silent"`, constant cause), so repeated silence is caught by the existing `sameCauseMaximum` (3) and ends the plan as `slice-worker-failing`, plus the existing total restart and settle bounds. The restart path already waits for the host warden to calm (`awaitCalm`).
- Bilingual message `host-slice-worker-silent` (schema) and text key `resident.slice-worker-silent-past-its-bound` (texts).

## Files
- 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🏗️composition/🌐️host/👷️slice-pool/🟨️.mjs
- 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🏗️composition/🌐️host/👷️slice-pool/🔕️quiet/🟨️.mjs and 🟨️.d.mts
- 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🧬️schema/🔣️.json
- 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📖️texts/🔣️.json
- 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🧪️tests/🤐️slice-silence/🟦️.ts (new; 4 tests pass via `repo test-file`)

## Notes
- The running service must restart to pick up the change (`serviceRevisionFiles` already lists the pool and schema, so a new service generation is started on its own).
- A genuinely slow worker step that sends no progress for 10 min would now be restarted; raise `sliceSilence.milliseconds` if that is ever legitimate.

## Open item

- `quiet-service` test "hold, then a second silence…" failed twice in a row. That test never touches the slice pool, and it exercises a client file with uncommitted changes from other machines. The cause is not isolated yet.
