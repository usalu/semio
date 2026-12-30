# 🤝 Handoff: Single-Family Houses (2026-12-24)

For a new chat. Read this file, then `summary.md`; `third-pass.md` only if a house is to be changed.

## State

- Order of the dev: remodel the architectural houses like an architect, remove logical errors, fix the poor display. **Done:** eight houses published in `🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🏠️houses`, 40 style renditions with 0 problems, site display rebuilt, layout, colour and model rules always on.
- Last proof: seven house suites at level long over the published files, all passed, parity 36 of 36. Release site built once with vite directly (13 min 41 s), before the last corrections of the houses.
- Nothing is committed by this work, nothing is deployed.

## Open

1. **Repo site build**: green, prototype and release (24 December, 21:41); all eight houses are in the release synced to `~/Documents/staffage.semio-tech.com`.
2. **`repo dependencies ensure`** (g1-m03-387): failed once after 34 minutes, exit 0 since; cause not found; the error now names the path. Tests with python oracles run with `SEMIO_PYTHON=/Users/ueli/Documents/semio/.venv/bin/python`.
3. **Hillside styles**: redrawn with Fable 5.2 on 25 December, each reviewed by a second agent and all true findings corrected (`hillside-styles.js`, `../reports/styles-<style>.md`). Left to the dev: commit and push of `~/Documents/staffage.semio-tech.com`.

## How to change a house

- Edit `../assets/<slug>/*.py`, never the JSON; run the script; fast check: `r3-validate.ts --file <json>` in the tool ticket `☀️14/PERFECT-HANDCRAFTED-3D-MODELS-…`.
- `sh chain.sh <slug>` does full proof, silhouette gate, check CLI and publish, and prints PUBLISHED or the failure. Full proofs queue one after another (`run.sh`); exit 137/143 is the memory guard of the Mac.
- Afterwards `🧰️check-styles-all.ts --asset <slug>` in the styles ticket `☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-…`.
- Look: preview `staffage-site-native` (port 6072), `#/houses`.

## Lessons

- Few agents, fresh ones with an exact brief; waiting belongs in a script. Twelve at once used up the weekly limit.
- Haiku is reliable with one measurable question and a script, not with open audits.
- About 5 GB of disk were free; the build cache `.cache/b/d` (22 GB) is shared with other sessions.

## Repo build

**Green** (2026-12-24, 11:59): `repo run @teaching/staffage-site:build` exit 0, 3228 modules, Vite 18 min 19 s, 50 min in all; log `🗑️generated/staffage-site-build-3.log`, run `20261224T100930058Z-82261-1gfhy3`. Not deployed.

- g1-m03-393 (resolved): a staffage preview wrote its Vite cache (`staffage-preview-vite`) below the unmounted Native root `.cache/b/p/m`; a mounting owner now moves such entries to a sibling quarantine (`m-stranded-1798083196174`), a mounted-only reader refuses and names them.
- The release build read each catalog file a second time at the end and failed on any edit made meanwhile. The Vite plugin now keeps the payload made from the checked text in a temporary folder and ships that. Feature and test `🌐️site/🧪️tests/🧳️deferred-payload` updated; its 6 scenarios pass when run directly with the repo's bun (`repo test-file` was not finished after an hour of prerequisite planning).
- Still true: a TypeScript source saved in the middle of a build can tear it (seen once, `"turnedBone" is not exported`); run it again.
- g1-m03-395 (resolved): the automatic retry after changed inputs now gets its own admission per attempt (`perAttemptExecuteV1`, law `🧭️invocation/🏃️run/🧪️tests/attempt-admission.test.ts`); not yet seen in a real broken site build.
