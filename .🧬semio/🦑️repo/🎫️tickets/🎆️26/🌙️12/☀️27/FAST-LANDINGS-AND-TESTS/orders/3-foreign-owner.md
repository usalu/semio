# 📮️ Landing order: `a-foreign-owner-stop-first-stage`

Sum `a5b175057d4b62adb1b67dd941c05098af3adc6c0e03937b9f416672b1a9f5e1`, 5 files. A capacity stop of another owner never counts a project as inferred (on live's text, lands before closures-are-derived)

## Command, from the root of the checkout

```bash
python3 -I ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️17/SATURATE-WORK-FLEET-WITH-REMOTE-EXECUTION-AND-REMOTE-CACHE/apply-stage.py" a-foreign-owner-stop-first-stage --write
```

Dry run at 06:15:43: asked for: ownerStopBelongsToScopeV1 | 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧠️memory/🎯️owner-scope/🟨️.mjs; RECEIVERS: all 15 have it; dry run, nothing written.

## Receiving machines, g1-m03 among them

- asked for: ownerStopBelongsToScopeV1 | 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧠️memory/🎯️owner-scope/🟨️.mjs
- RECEIVERS: all 15 have it
- Readiness: tools stays | a-foreign-owner-stop-first-stage
- Read at 06:17:37, records first, then the machine itself.

## Roles that restart on every machine (`restarts-roles.ts`)

- agent restarts: code it only uses, after 5 min without a further change, at the latest 30 min | 📥️inference/📦️project-nodes/🟨️.mjs
- cache restarts: code it only uses, after 360 min without a further change, at the latest 1440 min | 📥️inference/📦️project-nodes/🟨️.mjs
- graph restarts: code it only uses, after 2 min without a further change, at the latest 9 min | 📥️inference/📦️project-nodes/🟨️.mjs
- pool restarts: code it only uses, after 1.5 min without a further change, at the latest 10 min | 📥️inference/📦️project-nodes/🟨️.mjs
- ready restarts: code it only uses, after 2 min without a further change, at the latest 10 min | 📥️inference/📦️project-nodes/🟨️.mjs
- health restarts: code it only uses, after 360 min without a further change, at the latest 1440 min | 📥️inference/📦️project-nodes/🟨️.mjs

## Files in their order

1. new `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/📦️project-nodes/🧪️tests/🎯️foreign-owner-stop/🔣️.json`
2. new `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/📦️project-nodes/🧪️tests/🎯️foreign-owner-stop/🧬️schema/🔣️.json`
3. new `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/📦️project-nodes/🧪️tests/🎯️foreign-owner-stop/🐍️.py`
4. new `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/📦️project-nodes/🧪️tests/🎯️foreign-owner-stop/🟦️.ts`
5. changed `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/📦️project-nodes/🟨️.mjs`

## Way back

```bash
python3 -I ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️17/SATURATE-WORK-FLEET-WITH-REMOTE-EXECUTION-AND-REMOTE-CACHE/apply-stage.py" a-foreign-owner-stop-first-back-stage --write --receivers-read="roll-back of a-foreign-owner-stop-first-stage"
```

It puts the 1 changed files back to live's text of 06:15:43; new files stay and nobody loads them then. It fits only once the stage is live.

## Papers

- Tests: its own test 2 of 2, red on live's text (04:37). `set-aside` 3 of 3. `too-heavy` 6 of 7; the red case "a limited machine reads alone" is red on live too, where 5 of 7 are green: `~/.local/share/semio/light-turns/jobs/too-heavy-live-CHECK-ONLY-stage-9e162186-1798688326.log`. The stage mends the other red case of live.
- would-promote: promotable, captured again at 06:05, behind bundle 2.
- Open: 65 wider tests of `lean-builds`, log `FIT-EVERY-BUILD-STEP-TO-SMALL-WORKERS/🗑️generated/owed-stages/foreign-touched.log`.
- Exported types (05:36): the only program file is `🟨️.mjs`; its declaration file does not change, so no exported type does.
- Types: CLEAN at 05:50, 36 of 36 files, parts 1 and 2 of joint check 27.
- The 65 wider tests of `lean-builds` (05:43, log `owed-stages/foreign-touched.log`): 43 files green, 5 red (7 cases), 17 not run (limit of memory or of 20 minutes). The 5 red files are red on live with the same 7 cases (`fetch-first` 1, `stale-line` 1, `look-job` 2, `preflight` 2, `closure-answer-refresh` 1; logs `owed-stages/stage-<name>.log` and `live-<name>.log`). The 17 run now with 1,536 MB.
- Call for the types: from FAST-LANDINGS-AND-TESTS, `python3 -I judged.py joint-types-27-CHECK-ONLY a-foreign-owner-stop-first`.

## Tests to run on live afterwards

- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/📦️project-nodes/🧪️tests/🎯️foreign-owner-stop/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/📦️project-nodes/🧪️tests/🛑️too-heavy/🟦️.ts`
