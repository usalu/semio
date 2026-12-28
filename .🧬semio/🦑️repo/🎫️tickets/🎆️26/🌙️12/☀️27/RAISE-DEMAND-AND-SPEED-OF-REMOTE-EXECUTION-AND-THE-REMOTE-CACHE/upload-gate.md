# 🚧️ The upload gate (27 December)

Stage `upload-gate-stage`, on live, not checked in the real tree yet.

## What was wrong, and what was not

- The gate file was never written: two settings were missing in the schema, the error was swallowed, and the uploader never recorded a refusal.
- A refused machine did **not** send without limit: the transport already holds 401 and 403 back, for 5 s doubling to 10 min. What went on were the retries, the rewriting of queue files, and that nobody was told.
- g1-m12 is another matter: its results are accepted today. The server refuses them only with `refuse-old-contract-stage`, and its uploader is old code.

## Answers and what the uploader does

| Answer | Meaning | Action |
|---|---|---|
| 401, 403 on a write | this machine is refused | pause, one tiny probe after 15 s, doubling up to 15 min |
| 422 | this result is refused | the job is dropped as before; 16 in a row pause the machine, up to 5 min |
| 507, 429, 5xx, none | full, busy or down | unchanged |

Waiting jobs stay at most 4 h and at most 2048 of them. A changed credential opens the gate at once. An unreadable or unwritable gate file is told once per process, and uploading goes on.

## Proposal for old uploaders (not built)

The server pauses an origin for 10 min when it sent 16 results of an old contract within 10 min and no current one in that time: 403 for its files, results and claims. By reading, the client of 23 December then stops sending bytes, except for a few per pause. Risk: a new build that starts on that machine during a pause cannot upload for up to 10 min. Better is to update the machine.

## Other places that swallow the error of such a file (not changed)

`📡️client/🟦️.ts` 39, 87, 99, 104; `📡️client/🪜️ladder/🟦️.ts` 33, 45, 46; `🛰️fleet/🚧️refusal/🟦️.ts` 71, 80; `🚀️offload/🚦️admission/🟦️.ts` 42, 53; `🚀️offload/🧠️verdicts/🟦️.ts` 25, 38: a refusal or pause is forgotten, so it asks again. `🧵️lane/🟦️.ts` 50, used at 274: an unreadable lane record counts as "not held"; the collector could then remove a lane that is held for a restart.
