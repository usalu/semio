# TypeScript suites of Sourcing, re-run, 2026-12-15

Route: `repo test-file` (files passed in batches of 2 to 11). Run logs: `🗑️generated/ts-dec15-b1.log`, `ts-dec15-b2.log`, `ts-dec15-b3.log` in this ticket folder. Input list: `typescript-suites-final-dec14.md`, resolved paths in the scratchpad `suites.txt`.

Result: 28 files, 25 pass, 3 fail (5 failing tests: `sourcing-paths` 1, `completion-group` 1, `catalog/🧩️integration` 3).

| file | pass/fail | first failure (bun test, verbatim, max 300 chars) |
| --- | --- | --- |
| `✏️s/🔌️plugins/🪵️sourcing/🧪️tests/🧭️dev-route/🟦️.ts` | 3/0 | |
| `🌎️hub/🧩️compositions/🪵️sourcing/🧪️tests/🟦️.ts` (from repo root) | 2/0 | |
| sourcing `demo` example (`📚️examples/🎬️demo/🧪️tests/🧩️example/🟦️.ts`) | 1/0 | |
| sourcing `demo-session` example (`✏️editor/📚️examples/🎬️demo-session/🧪️tests/🧩️example/🟦️.ts`) | 1/0 | |
| sourcing `🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🟦️.ts` | 49/0 | |
| `🌎️hub/🎛️commands/🏷️trusted-catalog/🧩️retained-preflight/🧪️tests/🟦️.test.ts` | 2/0 | |
| `🛠️dev/🌱️birth/🧪️tests/sourcing-retained.test.ts` | 1/0 | |
| `♻️activation/🪪️instance/🧪️tests/sourcing-paths.test.ts` | 1/1 | FAIL cut scoped Sourcing instance and staging paths fit both path budgets: error: expect(received).toBeLessThanOrEqual(expected) \| Expected: <= 256 \| Received: 258 |
| `♻️activation/🪪️instance/🧪️tests/sourcing-verify.test.ts` | 1/0 | |
| `♻️activation/🪪️instance/🧪️tests/compact-stage.test.ts` | 2/0 | |
| `♻️activation/📸️prepared/🧪️tests/sourcing-activation.test.ts` | 1/0 | |
| `♻️activation/📸️prepared/🧪️tests/held-policy.test.ts` | 2/0 | |
| `♻️activation/📸️prepared/🧪️tests/retained-reuse.test.ts` | 1/0 | |
| `🎮️playground/📸️prepared/🧪️tests/sourcing-selection.test.ts` | 1/0 | |
| `🎮️playground/📸️prepared/🧪️tests/emitter-pin.test.ts` | 1/0 | |
| `🎮️playground/🧮️passes/🧪️tests/required-routing.test.ts` | 1/0 | |
| `🏁️completion/🧪️tests/completion-group.test.ts` | 0/1 | FAIL the retained consumer refuses missing, mixed and changed producer artifacts: error: expect(received).toBe(expected) \| Expected: true \| Received: false |
| `🏁️completion/🧪️tests/group-routing.test.ts` | 3/0 | |
| `🏁️completion/🧪️tests/completion-roster.test.ts` | 2/0 | |
| `🏁️completion/🧪️tests/retained-emitter-pin.test.ts` | 1/0 | |
| `🧾️receipt/🧪️tests/roster.test.ts` (under `🏃️process/📦️artifacts/🏗️native-build/`) | 1/0 | |
| `🌎️hub/🏗️bootstrap/🧾️provenance/🧭️bootstrap-selection/🧪️tests/🧩️extensions/🟦️.test.ts` | 1/0 | |
| `✏️s/🧑‍💻dev/🧩️catalog/🧪️tests/🧩️integration/🟦️.ts` | 7/3 | FAIL Specific original catalog completion > independently enumerates every current deployed source identity and verifies each committed descriptor pair: AssertionError: false == true \| generatedMessage: true, \| actual: false, \| expected: true, |
| bootstrap `provenance/🧪️tests/🟦️.ts` | 1/0 | |
| bootstrap `singleton-selection.test.ts` (`🧩️mixed/📦️staging/🧪️tests/`) | 1/0 | |
| bootstrap `source-binding.test.ts` (`🧩️mixed/📦️staging/🧪️tests/`) | 1/0 | |
| `🛍️products/🦑️repo/.../🏗️build/🌡️host-capacity/🧪️tests/🚪️root-command/🟦️.ts` | 17/0 | |
| `🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🪢️ancestors/🟦️.ts` | 21/0 | |

## Changes against the dec14 final table
- `sourcing-paths`: was 2/0, now 1/1. Path budget 256 exceeded by 2 chars.
- `completion-group`: was pass, now 0/1.
- `catalog/🧩️integration`: 7/3, same as the dec14 "before" state, not the final 10/0. The three failures are the same tests as in the other rows (source census walk, boot plan lacking `stdio-text`, forms boot `playbook-module-procedural` missing).
- `retained-reuse`, `roster` (native-build), `bootstrap-selection/🧩️extensions`: pass, as in dec14 final.

## Notes
- Not run: the "Open" items of dec14 (`retained-browser.test.ts`, `factory-consumer.test.ts`, `factory-route.test.ts`, `factory-activation.test.ts`), because no source exists for them.
- `roster.test.ts` matched one file only, under `🏃️process/📦️artifacts/🏗️native-build/🧾️receipt/`, and was taken as the table's `...🧾️receipt` row.
- Module-only scripts (`rust-package-commands`, `document-contract`) skipped, as requested.
- Nothing deleted. The `.cache/f/runs/` run directories under the repo were created by `repo test-file`.
