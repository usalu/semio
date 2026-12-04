# Hub CAD end-to-end status (2026-12-04)

## Findings
- `repo show projects` refuses a whole-workspace read on this machine (no sealed graph); `repo show project <name>` and `repo test-file` work.
- `🌎️hub/🧪️tests/🔐️cad-root-ingress` holds only a schema (`🧬️schema/🔣️.json`); it has no test file and no referrer. Nothing to run.
- The live CAD root e2e `🌎️hub/🧪️tests/🤝️two-client-document/📐️cad-authenticated-root/🟦️.ts` is skipped unless `HUB_E2E=1` and `HUB_CAD_ROOT_E2E=1`. It needs a release hub build, a published isolated trusted catalog and the live release-storage gate (`🌎️hub/🧪️testing/🎛️run/🚪️acceptance`, `repo ./📜️script.ts test authenticated-cad`). It covers creation, two-author open plans, socket grants, a B socket drop and reload. It sends no CAD edit commands, so convergence of CAD edits is not asserted there.
- Machine is capacity starved (load 8 to 13, 2 GB floor); every `repo` job waits minutes in the capacity and scheduler queues.

## Commands and results
| Command | Result |
|---|---|
| `repo test-file -- 🌎️hub/🧪️tests/🤝️two-client-document/📐️cad-authenticated-root/🧪️tests/🟦️.ts` | green, 4 pass, 0 fail |
| `repo test-file -- 🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/🛠️cad/🧪️tests/🔬️runtime-groups.test.ts` | green, 2 pass, 0 fail |
| `repo run @semio-tech/cad-plugin:test` (cargo `semio-hub-cad`: surface, assembly) | see Pending |
| `repo run @semio-tech/stdio-cad-plugin:test` | see Pending |

## Fixes
None needed so far; no failure was found.

## Pending / remaining
See the final section updated at the end of the run.
