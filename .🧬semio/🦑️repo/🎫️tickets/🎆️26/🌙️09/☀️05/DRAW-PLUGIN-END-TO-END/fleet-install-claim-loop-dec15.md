# Fleet install claim loop (2026-12-15)

## Root cause
`fleetInstallAcquireV1` (fleet-fetch/install) looped `claim -> wait -> awaitStored -> attempt`. Three paths re-entered immediately:
- The fleet answers `stored` but the manifest cannot be restored: `attempt()` returned false without recording a definite outcome, so the loop claimed again. The claim is still "held", the long poll answers `stored` at once, and the cycle repeats until the 30 min bound. Each turn emitted a `wait` event, which printed "another machine builds this output" (about 56,000 times).
- A retired origin (`stale-base-write`): the claim route answers 403, but any status other than `full` counted as "wait". The loop never ended.
- No backoff existed between iterations, and `awaitStored` ignored non-200 answers.

## Fix
- `fleetInstallClaimLoopV1` is a pure state machine over an io record, so one corpus drives it in any language.
  - It never claims when the origin may not write (local registry status retired, conflict or invalid).
  - A 401/403 or other non-200/409 claim answer, or a `full` table, is final: install locally, no upload.
  - A `stored` answer whose restore fails is final (`stored-unrestorable`): install locally, no second claim, and the pack is repaired by a replacing publish unless the origin is denied.
  - A genuine wait sleeps with a doubling backoff (250 ms to 5 s, policy values in the fleet-fetch schema) between long polls. Long polls are clamped to the remaining time, the bound is the 30 min deadline, `check()` runs on every turn and in 250 ms sleep slices (cancellation), and `wait` events carry waited and bound milliseconds (progress).
  - `awaitStored` now takes the slice and treats non-200 as unavailable.
- Setup reports once, in en and de: one `claim-<reason>` text on the single `local` event; the waiting line shows `{seconds}` of `{bound}` and prints at most every 30 s.

## Tests
- Corpus `install/🧪️tests/claim-loop-vectors.json` (15 vectors: stored-unrestorable, stale, retired origin, 403/401, unavailable, full, real concurrent builder restore and lapse takeover, deadline with slices and sleeps, backoff cap, failed long poll, cancellation).
- Oracle `install/🧪️tests/claim-loop.py` replays the vectors in an independent Python model; the TS test compares both and an acquire-level test counts one claim and one reason.
- `repo test-file` on install tests: PASSED (43 pass, 0 fail).
- Setup tests: 10 pass, 1 fail. The failing test (`...builds locally and says why`) checks `error.message.startsWith("missing ")` on a localized refusal text, which is German on this machine ("{root} fehlt"). That code path is untouched. A rerun with SEMIO_LANGUAGE=en could not get capacity.

## Not verified
`repo run repo-mcp:install` was not run (the capacity ledger was saturated and it would rebuild the shared binary). Count "another machine builds" in its log to verify. Expect at most one line per 30 s of real waiting and one local reason.
