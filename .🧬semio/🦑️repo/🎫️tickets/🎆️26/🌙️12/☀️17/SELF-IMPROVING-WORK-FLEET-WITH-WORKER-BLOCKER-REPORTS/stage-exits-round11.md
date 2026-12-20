# Stage exits without a usable reason (round 11)

Short names: `ready/` = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/`, `cap/` = `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/`, `boot/` = `🧰️framework/🛍️products/🦑️repo/🔨️modules/🔩️native/🥾️bootstrap/`.

## 1. g1-m21-22 (14x), g1-m21-32, g1-m06-48: "the stage is gone"

Cause (evidence: raw events in `🚧️blockers/g1-m21.jsonl` seq 22 and 32, `g1-m06.jsonl` seq 48): every detail ends in `TypeError: undefined is not an object (evaluating 'policy.stages.some') at deferred (.../🏃️wrapper/🟦️.ts:28:120)`. The wrapper died of its own exception while it waited for disk deferral (`readyWrapperDiskDeferredV1`), before it wrote an exit file, and the supervisor then blamed "a SIGKILL from a person or a program". All 14+ sightings are between 12-18 21:59 and 12-20 05:45, all with the old line 28 (`policy.stages.some(...)`).
Status: already fixed in the tree before this round (files dated 12-20 08:32): the wrapper reads `schema.definitions.Stages.const`, `🏃️wrapper/💥️crash/🟦️.ts` installs `uncaughtException` and `unhandledRejection` handlers that print the error and write the exit file with status 70 (`wrapperCrashExit`), and `readyWrapperCrashOfV1` / `readyVanishedLineV1` name a crash when the log tail holds one. No sighting after 12-20 05:45.
Verified this round: a real bun process that throws after a top-level `await` reaches the handler (scratch probe, then the new test below).
Added:
- The crash line is now `wrapper crashed: <stack> / Wrapper abgestürzt: <stack>` (error first, so the blocker summary, which cuts at ` / `, names the error instead of only "wrapper crashed").
- Cause pattern `^\s*wrapper crashed: \S` in the blocker report policy, so the crash is the cause line.
- Test `ready/🏃️wrapper/💥️crash/🧪️tests/🟦️.ts`: new real-process case (writes the exit file with status 70, stderr names the TypeError, both languages). 3 pass.
Residual: workers that still run an old wrapper copy until their next restart (the wrapper file is read per stage start, so the next stage launch picks it up).

## 2. g1-m15-119 (12x): "Stopped by this readiness supervisor at : timeout"

Two causes.
a) The empty value is an artifact of the summary normalisation, not of the emitted text. The log line is complete (`Stopped by this readiness supervisor (process 47801) at 2026-12-19T07:39:58.050Z: timeout. ...`); the summary rules strip the process id and the time stamp and leave `at :`. Fix: summary rule `\s+at\s+(?=:)` -> `` in `ready/📣️blocker-report/🧬️schema/🔣️.json` (before the generic whitespace fold), summary vector added. The summary is now `Stopped by this readiness supervisor: timeout. The reason was recorded ...`.
b) The grant is too tight. Evidence: `ready-log-workspace-stalled.txt` of m15 and the blocker detail: `[capacity] run-many: sized at 46% ...`, `admitted run-many: 1 job(s), 413 MB reserved`; the graph gate of that process reports `needed 350 MB live of its grant of 413 MB`. The run is a service-planned (client) run: it reserves the small learned quiet size (`forecastHostQuietV1`: quiet peaks against `quietReferenceMegabytes` 512), but it still reads the project graph slice in its own process (1.56 million objects, 350 MB live). The footprint gate (`🧠️memory/🦶️footprint`, softPercent 60, hardPercent 85) therefore stood at 85% of 413 MB = 351 MB: every 30 s a forced collection plus heap census ("collected and shrunk" three times in the window) and up to 20 s waits for new work, until the stage timeout (the build ran 4.5 h, 03:08Z to 07:39Z). The grant, not the heap, is wrong: the heap holds what the graph needs.
Fix (sizing): new optional policy `estimates.quietMinimumMegabytes` (schema in `cap/🧬️schema/🔣️.json`, type in `cap/📏️decision/🟦️.ts`, applied in `cap/🌦️forecast/🟦️.ts`), value 640 MB in `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json` = ceil(350 / 0.60): the live graph read sits below the soft share, so no settle loop starts. It stays below `quietMaximumMegabytes` 1024; a run that outgrows it still asks for growth.
Test: `cap/🧪️tests/🧱️quiet-floor.test.ts` (+ `🧱️quiet-floor/🧪️vectors.json`, Python oracle `🧱️quiet-floor/🐍️.py` computing ceil(live*100/softPercent) from the footprint schema): the declared policy is at least the oracle figure and at most `quietMaximumMegabytes`; a quiet class that peaked at 120 MB reserves the floor, one that peaked at 900 MB keeps its size. 2 pass.
Residual: the 12-19 sightings ran an older wrapper/door; the stage timeout itself (4.5 h) is a separate knob and was not changed. A heap that grows past 640 MB live still waits at the hard share (by design).

## 3. g1-m21-6 (23x), g1-m08-88: "the stage ended (exit status N) and its log holds no cause line"

Cause: the lines `[semio] The Node.js pin 24.22.3 in .../🥾️bootstrap/🧬️schema/🔣️.json differs from package.json engines.node 24.15.0; update the pin.` and `[semio] Node.js provisioning failed; ...` start with `[`, which the blocker policy declares noise (`^\s*[\[{]`, for JSON and data rows), so no line counted as a cause and the emitter wrote "no cause line".
Pins now agree: `package.json` `engines.node` = 24.22.3 = all six Node.js assets in `boot/🧬️schema/🔣️.json` (they differed transiently while the pin was bumped). New check: `boot/🧪️tests/📌️node-pin/🟦️.ts` + Python oracle `📌️node-pin/🐍️.py` (engines version equals the one pinned version, six platforms, version in each URL). 1 pass.
Cause patterns added (blocker report policy `ready/📣️blocker-report/🧬️schema/🔣️.json`, `causePatterns`):
- `^\s*\[semio\] The \S+ pin .* differs from \S` (the pin line wins over the generic "provisioning failed" line, which stays noise);
- `^\s*\[implementation\] .*(?:cannot be promoted|cannot run)` (g1-m08-88, exit 75: no sealed snapshot / sync cannot run; that stage also reports through the source-in-flux path);
- `^\s*wrapper crashed: \S` (item 1).
Vectors added to `ready/📣️blocker-report/🧪️vectors.json` (`causes`: node pin, wrapper crash, refused promotion; `causeLines`: pin mismatch needs no cause line; `summaries`: supervisor stop). The folder was quiet (last foreign write 16:42, my edits 17:00 or later, additive); the other agent should rebase its vectors on this file. `ready/📣️blocker-report/🧪️tests/🟦️.test.ts` (TS plus Python model): 15 pass.

## Pre-existing failures seen (not caused by this change)
- `cap/🧪️tests/🌤️followup.test.ts` "A declared envelope sizes an end-to-end target ...": expected request lacks `mandatoryPlan` and `minimumMegabytes: 7680` (request sizing, another session's work).
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧪️tests/host-policy.test.ts` "rejects an image-attachment ceiling": `/attaches` is not rejected.

## Files
Created: `ready/🏃️wrapper/💥️crash/🧪️tests/🟦️.ts` (changed, see below), `cap/🧪️tests/🧱️quiet-floor.test.ts`, `cap/🧪️tests/🧱️quiet-floor/🧪️vectors.json`, `cap/🧪️tests/🧱️quiet-floor/🐍️.py`, `boot/🧪️tests/📌️node-pin/🟦️.ts`, `boot/🧪️tests/📌️node-pin/🐍️.py`, this report.
Changed: `ready/🏃️wrapper/💥️crash/🟦️.ts`, `ready/🏃️wrapper/💥️crash/🧪️tests/🟦️.ts`, `ready/📣️blocker-report/🧬️schema/🔣️.json`, `ready/📣️blocker-report/🧪️vectors.json`, `cap/🧬️schema/🔣️.json`, `cap/📏️decision/🟦️.ts`, `cap/🌦️forecast/🟦️.ts`, `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json`.
Removed: none. Not touched: `🛰️sidecar/🗄️cache`, AGENTS.md.
Install needed: yes for the policy and wrapper to reach running workers (coordinator decides; I did not run any install).
