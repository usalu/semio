# App tests that fail on live, 28 December 2026, about 22:52

App tests, not fleet. We repair none of them. Each was run directly with `bun test` on the hub, with booked memory. When each began to fail was not measured. Files below `🧱️elements/🏛️ShellHost` unless named.

| Test | Fails | Reason seen |
|---|---|---|
| `⚡️host-effects/🎛️view-state-effects/🧪️tests/emitter-views.test.ts` | 2 of 3 | `applySetActiveToolEffect` now returns `{ viewState, changed }`; the test expects the view state itself |
| `⚡️host-effects/🛟️document-recovery/🧪️tests/🟦️.test.ts` | 1 of 2 | the test expects that the browser's own store asks no server; four requests are made (opened, aside, cancelled, failed) |
| `🖱️shell-actions/🧭️input-funnel/🚀️program-dispatch/🧪️tests/🟦️.ts` | 3 of 7 | the code calls `core.isViewerReadOnlyFault`, which the test's stand-in does not have |
| `🖱️shell-actions/🧭️input-funnel/🧪️tests/🚪️guest-callers/🟦️.ts` | 2 of 3 | the list of allowed calls into a program is older than the code: more calls to `loadAppDocumentArchive`, `openNaturalFile`, `saveNaturalFile` and others |
| `🛫️spawned-session/🟢️request-service-operation/🗣️refusal/🧪️tests/sentence.test.ts` | 1 of 1 | one refusal gets "This service is unavailable." instead of the sentence about shared spaces |

Known separately: `🧪️tests/🧩️contributions-push/🟦️.ts` (missing `hostedContributionReceiversV1`, asked g1-m21) and `🚦️input-order/🖱️viewport/🧪️tests/🟦️.test.ts` (missing `resolveWindowUtilityV1`, `window-utility-shared-tool-stage`).

## Also red, in `🏪️store/👷️worker`

| Test | Fails | Reason seen |
|---|---|---|
| `🧪️tests/📁️revalidate/🟦️.test.ts` (new, m21, 22:41) | 4 of 5 | not read; its six direct imports are the same on g1-m21 as on live |
| `🧷️actor-reservation/📥️original-media/🧪️tests/effect-owner.test.ts` | 5 of 7 | the stand-in has no `session.mutationBarrier` |
| `🧩️actor-wire-helpers/🧪️tests/🧪️revision-refusal.test.ts` | 1 of 2 | the same |
| `🤝️peer-edits/🧪️tests/🟦️.test.ts` | 1 of 3 | `covered` is undefined |
| `📮️hub-outbox/🧪️tests/🏠️local-only/🟦️.test.ts` | 1 of 2 | "document transport has no owner" |
| `🧪️tests/🔁️acyclic-import-graph/🟦️.ts` | 1 of 2 | the worker's files import each other in a circle |

## Through `repo test-file` on g1-m11, 22:55 to 23:07

| Test (below `🧱️elements`) | Fails | Seen |
|---|---|---|
| `🛠️ShellHelpers/🧪️tests/⌨️tool-line/🟦️.tsx` | 5 cases | Escape clears the line first and then leaves the tool (4), focus stays in the line after a commit (1) |
| `🏛️ShellHost/⚡️host-effects/📥️document-load-effects/🧪️tests/🟦️.ts` | 3 cases | early preview of a picture by type or header (2), chooser stops at its first refused chunk (1) |
| `🏛️ShellHost/⚡️host-effects/🎛️view-state-effects/🧪️tests/emitter-views.test.ts` | as above | the same as in the direct run |

Green in the same runs: WindowSearch, program-retirement (3 files), thumbnail, DocumentLibrary, window-search-commands, window catalogue, natural-file-action. `shell-actions/export-opening.test.ts` did not appear in the output, so it is not judged.
