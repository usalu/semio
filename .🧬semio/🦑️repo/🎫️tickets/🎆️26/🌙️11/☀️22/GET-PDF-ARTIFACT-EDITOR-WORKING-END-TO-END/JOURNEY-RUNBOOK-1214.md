# PDF 1.7 editor browser journey: runbook against a running playground

Scope: run `pdf-pane-journey.ts` against an already running PDF 1.7 editor at a URL, with the fewest prerequisites. Read-only research; no files were changed except this report.

Ticket: `T=.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PDF-ARTIFACT-EDITOR-WORKING-END-TO-END` (relative to `/Users/ueli/Documents/semio`).

## 1. Prerequisites (what the journey actually needs)

- **Running editor**: any origin that serves the PDF 1.7 editor at `/` and its descriptor at `/🔌️plugin-modules/📘️stdio-pdf/🔣️.json`. The page must report beacon `ready:stdio-pdf-1-7` within 240 s. Default URL is `http://127.0.0.1:6260/`.
- **Repo root as cwd**: `journey-kit.ts` uses `process.cwd()` as root for the fixture path. Always `cd /Users/ueli/Documents/semio` first.
- **Fixture**: `/Users/ueli/Documents/semio/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🧪️tests/🧫️fixtures/✏️edit-existing-pdf/2️⃣two-pages.pdf` (963 bytes, present). No generated fixtures are needed for `pdf-pane-journey.ts`; `PDF_JOURNEY_FIXTURES` is unused by it.
- **Bun**: `~/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun` (bun is not on PATH). Alternatively `repo tools exec --light bun -- <script>`, which is what `acceptance.ts` uses.
- **Repo CLI**: `~/.local/bin/repo`.
- **Browser**: Playwright (`require("playwright")` resolved from `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/📦️packages/🟦️typescript/package.json`; I did not confirm that resolution). Chromium comes from `~/Library/Caches/ms-playwright/chromium_headless_shell-1248`, which exists. The kit launches with `--in-process-gpu` (required on this macOS, see `journey-kit.ts`).
- **Oracle Python**: `uv` at `~/.local/bin/uv`, with pymupdf 1.26.7 and pypdf (plus fonttools) fetched by `uv run --no-project`. Needs network or a warm uv cache. Alternative: set `PDF_ACCEPTANCE_PYTHON` to an interpreter that already has pymupdf and pypdf.
- **Not needed for the journey itself**: the staged product in `.cache/b/p/m`, `fixed.dmg`, `mount-products.sh`, `run-round4-journey.sh`, `run-suite.ts`. Those only matter if you want the script to start its own host.

## 2. Environment variables

| Variable | Default | Meaning |
|---|---|---|
| `PDF_PANE_URL` | `http://127.0.0.1:6260/` | Running editor origin, with trailing `/`. |
| `PDF_JOURNEY_OUT` | `pdf-journey` | Evidence folder name under `T/🗑️generated/`. |
| `PDF_STEP_DEADLINE_MS` | 1200000 | Wall-clock cap per step. |
| `PDF_OPEN_BOUND_MS` | 120000 | Open File notice wait. |
| `PDF_SAVE_BOUND_MS` | 90000 | Save download wait. |
| `INSERT_WAIT_MS`, `ACT_WAIT_MS` | 20000, 2500 | Insert and action settle waits. |
| `PDF_JOURNEY_DEVICE` | unset | Playwright device name, optional. |

Locale is not an env var. It is chosen by the step name: `en` gives `en-US`, `de` gives `de-DE`. `SEMIO_LANGUAGE` is not read by the journey.

## 3. Command

Run from the repo root. Wrap in a capacity grant, because a plain `bun` browser run without a grant gets its browser tree SIGKILLed by the host warden (`e2e-harness-lifecycle.md` section 2).

```sh
cd /Users/ueli/Documents/semio
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PDF-ARTIFACT-EDITOR-WORKING-END-TO-END"
BUN=$(ls ~/Library/Caches/semio/runtimes/bun/*/bun | head -1)

PDF_PANE_URL=http://127.0.0.1:<port>/ PDF_JOURNEY_OUT=journey-<name> \
  repo capacity run --memory=2048 -- "$BUN" "$T/pdf-pane-journey.ts" > "$T/🗑️generated/journey-<name>.out.log" 2>&1
echo "exit $?"
```

Default step list (no args): `en de open-en open-de transfer-en transfer-de details-en details-de a11y-en a11y-de ops-en ops-de`. Pass steps as arguments to run a subset, for example `... "$T/pdf-pane-journey.ts" en de` for new-document only. `touch-en`, `touch-de`, `probe` and `expand` exist but are not in the default list.

Each step runs in its own browser process. Output lines are `RUN <step>` and then `PASS <verdict>` or `FAIL <verdict>`. Results are checkpointed to `T/🗑️generated/<PDF_JOURNEY_OUT>/journey.json`. Exit code is 0 only if every verdict passes.

Equivalent in the form `acceptance.ts` uses (the suite grant is `repo capacity run --memory=2048 --`):

```sh
PDF_PANE_URL=http://127.0.0.1:<port>/ PDF_JOURNEY_OUT=journey-<name> \
  repo capacity run --memory=2048 -- repo tools exec --light bun -- "$T/pdf-pane-journey.ts"
```

## 4. Oracle step (third-party PDF readers)

After the journey, validate every saved PDF with pymupdf and pypdf, plus the exact xref offset check:

```sh
cd /Users/ueli/Documents/semio
repo tools exec --light uv -- run --no-project --with pymupdf==1.26.7 --with "pypdf[crypto]" --with fonttools python -I \
  "$T/journey-oracle.py" all "$T/🗑️generated/journey-<name>"
```

This is the same invocation `command-python.ts` builds. Alternative: `PDF_ACCEPTANCE_PYTHON=/path/to/python` with pymupdf and pypdf installed, then `"$PDF_ACCEPTANCE_PYTHON" -I "$T/journey-oracle.py" all "$T/🗑️generated/journey-<name>"`. The oracle does not read `journey.json`; it reads the `*.pdf` files the journey saved. Its docstring still shows an older `uv run --offline` form.

## 5. Pass criteria

- Journey: every verdict `pass: true` in `journey.json`, and exit 0. Default run = 12 steps, each with 1 to 4 verdicts plus one "no console errors" verdict per locale. The most recent recorded result is round 8 (2026-11-27): **42 of 42** verdicts, en and de, with no console errors beyond known noise. The per-run evidence folder `pdf-journey-r9` is not present in the ticket's `🗑️generated` any more, so that count is cited from the notes, not re-verified.
- Oracle: exit 0, with every saved PDF read by both pymupdf and pypdf and every xref entry pointing at its `n 0 obj`.
- Checks in the default run (what a pass covers): new document (title, text, Save `%PDF-1.7`, reopen), out-of-range page notice (alert, assertive), open two-page fixture, incremental Save keeps original bytes as prefix, reopen, export/import, Details title and unknown-field notice, accessibility (headings, collapsed tree row, ArrowRight, move by Enter), page operations (insert page, rectangle, text, rotation, Save, reopen), per-locale console checks.

## 6. Starting the playground (only if you need a fresh URL)

Documented launch for the official-style dev playground (the one behind the notes on ports 58313 and 62285):

```sh
cd /Users/ueli/Documents/semio && repo ./📜️script.ts dev playground stdio-pdf-1-7 react prototype
```

It prints `[dev] serving stdio-pdf-1-7 for agent <owner> at http://127.0.0.1:<port>`. Use that origin with `/`. Set `S_OS_PORT=<n>` for a fixed port. Expect long waits: the notes record a graph-slice stall under load and the capacity queue. The documented fallback is the native launcher, which needs the staged product in `.cache/b/p/m/browser/prototype/modules/📘️stdio-pdf` (from `.cache/b/p/fixed.dmg` via `mount-products.sh`):

```sh
sh "$T/serve-pdf-native.sh"
```

This runs `serve-pdf-native.ts` under `repo capacity run --memory=1024`, on `127.0.0.1:6260` by default. It prints `ready on` (`run-round4-journey.sh` waits for that line) and writes `S_DATA_DIR` for local saves.

## 7. The retained preview on port 62285

- The ticket notes call it "the candidate preview" or "the retained preview" at `http://127.0.0.1:62285/` (runs `20261213T180736512Z-…`, `20261213T183754553Z-…`, `20261213T190414210Z-…`). It was a direct candidate preview that used the "existing preview backend". An earlier baseline on 58313 proxied to upstream 59098.
- **No ticket file records the exact command that started 62285.** Searches of `*.md`, `*.sh` and `*.ts` for `62285`, `S_OS_PORT`, `playground` and `serve` found only status lines. So it cannot be reproduced from the ticket alone. The closest documented route is the `dev playground` command in section 6, with `S_OS_PORT=62285` if you want that port.
- `source-acceptance.md` explicitly refuses ports 58313, 59098 and 62285 for the new source harness. Do not reuse those ports for a fresh acceptance run.

## 8. Known gotchas

- The journey does not start a host. If `PDF_PANE_URL` is wrong or the page never beacons `ready`, each step fails with a 240 s wait.
- Use the `journey-kit.ts` default URL only if you really run on 6260. Otherwise always set `PDF_PANE_URL`.
- Run steps one at a time if the machine is loaded (capacity waits can take minutes).
- Known noise is filtered (`semio-stream-mux` WebSocket failures on native hosts, the intended out-of-range `dispatch-failed` warning).
- The ticket's `🗑️generated` folder is large (about 720 entries). Output goes to `T/🗑️generated/<PDF_JOURNEY_OUT>/`, with `console-<step>-<locale>.log`, screenshots and `journey.json`.
