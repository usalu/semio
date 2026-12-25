# Panel stalls and three browser findings (24 December, after merged-7)

## 1 and 2. A panel does not show, or shows seconds late

Cause, by reading (**hypothesis until job `20-panel-wake` has run**):

1. Opening a panel dispatches a command or action. Its answer asks for a UI refresh; that pass goes into the guest at once.
2. The operation that writes the panel's window-transient state finishes later, on drain turns. Its completion asks for a second refresh.
3. `uiRefreshAlreadyAnsweredV1` joins the second request to the pass in flight when the scope is covered, no host input changed and `guestIngressGenerationV1` is unchanged.
4. Publishing a typed operation's completion did not bump that generation. The second request was dropped as answered, although the pass in flight had rendered the state before the operation. The panel waited for the next unrelated refresh (a `surface-visible` seen 4 to 5 s later in `merged7/pending.log`) or never came.

This fits the evidence: the palette panels (`rules-conditional`, `insert-chart`) never showed although `chart` saved a file with the chart; the column filter showed after 5 to 12 s the first time and 60 ms later.

Repair: `channel-adapter` notes a guest ingress when it receives an operation completion, before the subscribers ask for their refresh. Docstring of the generation updated.

Law: `operationCompletionPublicationBumpsIngress` in `🚪️ingress-generation-gate.json`, asserted through the real adapter in `📯️typed-operation-completion` (red without the repair: 1 of 162 fails; green with it).

No new component is needed: TypeScript only.

## 3. `xlsx-user-journeys.ts` exits at once

`keyboard` is a journey of `xlsx-feature-run.ts`, not of the user journeys. `browser-7.sh` now runs `roundtrip,sort-filter,rules,typing` and adds `keyboard` to the feature run. Harness call only, no tree change.

## 4a. No download after a refused entry

Cause, by reading (**hypothesis for the browser**, proven for the functions): Save File was gated twice, once by the route of the click and once by `saveNaturalFile`. The consent of the first question was dropped by a `setTimeout(0)`, so a route with a task in between asked again. The journey accepts one dialog (`page.once`); Playwright dismisses the second, which cancels the save without a notice.

Repair: a verb whose action asks itself (`saveArtifactFile`) is only ordered by `gridEntriesGateV1`; `gridEntriesSettledForV1`, called by the action, puts the one question.

Law: `questions` in `📬️grid-entries/🔣️.json`, run by `entries.test.ts` with a task between request and action, two rounds.

## 4b. `filter-apply` sent twice

Not solved. Reading shows one `Activate` binding on the Apply button and no second sender in the guest panel. Job `20-panel-wake` logs every message that names `filter-apply`.

## Suites

| Suite | Result |
| --- | --- |
| `entries.test.ts` | 30 pass |
| `commands.test.ts` | 13 pass |
| `retirement.test.ts` | 9 pass |
| `plugin-runtime-suite` and `ingress-generation-gate` (vitest) | 188 pass |

Type check (`tsc`) not run.

## Open: browser proof

`queue/20-panel-wake.sh` runs `probe/probe-panel-wake.ts` twice on merged-7: with the two repaired files swapped back (`browser/panel-wake-before/`), then with the repair. Output: `browser/panel-wake/wake-before.log` and `wake-after.log`. Expected if the causes hold: before, no content within 20 s for `rules` and `chart`, two dialogs or no download for `save`; after, content at once and one dialog with a download. It was still waiting in the queue behind the site and calculation jobs when this was written.

Stage and `xlsx-next` hold the same files.
