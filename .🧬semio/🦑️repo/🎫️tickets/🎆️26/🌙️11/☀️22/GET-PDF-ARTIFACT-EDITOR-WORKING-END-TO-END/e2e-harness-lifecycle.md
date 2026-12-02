# PDF editor browser e2e: harness and browser-lifecycle failures

Scope: harness and browser-lifecycle failures of the report `🗑️generated/a-sVhmZy/` (252/502 verdicts). Undo/redo and the zoom/fit/search lifecycle stall are owned elsewhere.

## 1. Run ONE suite in minutes (no full acceptance)

The staged product stays in `.cache/b/p/m/browser/prototype/modules/📘️stdio-pdf` (see `staged-e2e-route.md`). New script `run-suite.ts` starts a host the way `acceptance.ts` `loadHost()` does, generates the fixtures once (`🗑️generated/run-suite-fixtures`), runs one suite script under a capacity grant and stops the host:

```
# workspace root; bun only through repo
repo tools exec --light bun -- $T/run-suite.ts <suite-script.ts> [step ...]
repo tools exec --light bun -- $T/run-suite.ts sweep-views-history.ts fail-en      # ~1 min
repo tools exec --light bun -- $T/run-suite.ts pdf-pane-journey.ts a11y-en ops-en
```

- Steps are the arguments of the suite (`en`, `a11y-de`, `large-en`, `shell`, ...); no steps runs the suite default list.
- Report: `🗑️generated/run-suite/<suite>/journey.json` (verdicts), `console-<step>-<locale>.log`, screenshots. Console logs are overwritten per step.
- Reuse a running host with `PDF_PANE_URL=http://127.0.0.1:<port>/`; otherwise one is started (host log `🗑️generated/run-suite-host.log[.err]`).
- The command waits in the machine capacity queue first ("[capacity] waiting ..."); when other agents compile, start of the suite can take minutes. stdout is buffered behind `| tail`; read `journey.json` instead.
- Probes written for this ticket (same runner): `probe-lifecycle.ts`, `probe-selectors.ts`, `probe-shell.ts`, `probe-commands.ts`, `probe-history-budget.ts`, `probe-large.ts`.

## 2. "Target page, context or browser has been closed": cause and fix

Cause: the host warden (`🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden`, log `~/Library/Caches/semio/host-capacity/warden/warden.log`) SIGKILLs the whole tree of a subject of kind `browser`/`headless-browser` that runs WITHOUT a capacity grant ("it runs without a capacity grant and the host cannot carry it", reason `unadmitted`, root `bun .../GET-PDF-ARTIFACT-EDITOR-WORKING-END-...`, 1.3-1.7 GB). It is not an app crash and not a wasm trap:
- the page emits `close` and the browser `disconnected` 4 ms apart with no `crash` event and no console fault; `DEBUG=pw:browser` shows a plain exit;
- the kills in the log carry exactly the suite roots; the disconnects in the report come ~23 s apart (one step each), with every pass verdict already pushed (the `close` error is thrown by the step's `finally { context.close() }` after the browser was already killed, which masks the first error);
- a run without a grant died in the middle of `fail-en` (`go-to-page`); the same step run under `repo capacity run --memory=2048 --` passed all three verdicts. A full `pdf-pane-journey.ts` run under a grant produced no "browser disconnected" signal at all.

Fix: every suite runs under a grant:
- `acceptance.ts`: `suiteGrant = ["repo","capacity","run","--memory=2048","--"]` prefixes each suite command (the grant is inherited by the host's browser children).
- `run-suite.ts` wraps its child the same way.
Note for other agents: any browser script started with a plain `bun script.ts` (not through `repo`) is killed within seconds to minutes when the host is loaded; start it as `repo capacity run --memory=2048 -- ...`. The warden log also shows kills of sibling agents' ungranted suites during this work.

## 3. Insert Page `arg.height=undefined`

Not a missing fill. The `form` evidence of `act()` listed the command row (`role=treeitem`, `[id^="command."][id*=".arg."]`) next to its input; the row has no `.value`, so it printed `undefined`; the real input shows `arg.height.input=842` (filled). The failing verdict was `covered`: the Execute button sits at y=1006 in a 1000 px viewport, `elementFromPoint` returned null, printed as `top=undefined#undefined.undefined` and counted as covered.
Fix in `journey-kit.ts` `act()`: the `form` probe lists only `input|textarea|select` inside command arg rows, and the hit test scrolls the Execute element to the centre first. Result: `ops-en` passes both verdicts (insert page, rectangle, text and rotation survive Save; reopen).

## 4. 30 s `waitFor` timeouts

| Step | Verdict | Cause | Fix / evidence |
|---|---|---|---|
| journey a11y-en/de | stale selector | `getByRole("tree").first()` is now the footer Command panel (83 `command.app...` treeitems); the page strip is the second tree (`window:pdf.thumbnails/pdf-thumbnail-N`). | `pdf-pane-journey.ts` selects the tree that contains `[id^="window:pdf.thumbnails/"]`. `a11y-en` 5/5 pass. |
| content images-de | stale interaction | `click()` on `framework.window.pdfTextLayer.engagement.toggle` is intercepted by the Command panel row "Seitendrehung setzen…" drawn over it (Playwright: "subtree intercepts pointer events"). | `sweep-content.ts` folds the rails with `clickUncovered` (raises the covering panel first). Not rerun to the end (suite long). |
| views shell | see below | `getByText(/^Set Layout/)` after `framework.category.command`. | see below |
| views history-replay-en/de | APP failure | History panel editor form missing after Edit once the log is long. | `probe-history-budget.ts`: inserts 0/1/2/4 give entries 3/13/21/37 and editor inputs 3/3/3/0. Each insert logs ~8 UI command entries (Switch Panel Tab, Toggle Panel ...). At 37 entries the band says "Editing a mutation" but no `framework.history.editor.*` node exists (10 s wait; scrolling the panel does not help). Suspected cause: the 128-node per-surface arena (`UI_DOCUMENT_NODES`) drops the editor section (`time_travel_editor_sections`) when entries exceed ~30. The test stays unchanged (it needs 4 downstream mutations); not masked by a filter. |
| document large-en | APP failure | After the thesis open notice, the document never binds: console `error: [actor] original-turn.semantic pdf.text-layer.child: pdf text layer admission failed`, then `a document port that failed to bind could not be retired` and `os-shell a folder read-back could not be restored ... pdf text layer admission failed`; the Title textbox never appears. Log: `🗑️generated/run-suite/probe-large/console-probe-large-en-US.log`. Harness selector (`getByRole("textbox", {name:"Title"})`) is fine (works for small documents). |


## 5. Per-suite results

Run on the staged product, one suite at a time under a grant:

| Suite / step | Before | After |
|---|---|---|
| views fail-en | close error after first verdict | 3/3 verdicts pass |
| journey full run (all 12 steps, no ops fix yet) | disconnects in `en` | no browser disconnect signal; en/de new, open, transfer, details pass; a11y and ops failed on the two harness defects above |
| journey a11y-en | `waitFor` timeout | 5/5 pass |
| journey ops-en | `covered` fail | 2/2 pass + console verdict pass |
| views shell, history-replay-en/de | timeout | shell: fix written, unverified; history-replay: app failure (above), reproduced three times |
| document large-en/de | timeout / closed | app failure: text-layer admission refuses the thesis (above) |
| content images-de | click timeout | fix written, not rerun |
| a11y-de, ops-de, other suites | closed class | not rerun individually; same harness code paths, expected to follow en |

Not done: a complete re-run of all suites (the capacity queue was saturated by other agents' cargo builds; one suite waited more than 15 minutes for a 2 GB grant). Grant size was reduced from 3072 to 2048 MB (browser trees hold 1.2-1.7 GB; the browser kind admission is 1536 MB) so that suites are admitted sooner.

## 6. Files changed

- `acceptance.ts` (suite grant)
- `journey-kit.ts` (`act()` diagnostics and hit test)
- `pdf-pane-journey.ts` (thumbnail tree selector)
- `sweep-content.ts` (rail fold via `clickUncovered`)
- `sweep-views-history.ts` (Command panel re-toggle)
- new: `run-suite.ts`, `probe-lifecycle.ts`, `probe-selectors.ts`, `probe-shell.ts`, `probe-commands.ts`, `probe-history-budget.ts`, `probe-large.ts`
