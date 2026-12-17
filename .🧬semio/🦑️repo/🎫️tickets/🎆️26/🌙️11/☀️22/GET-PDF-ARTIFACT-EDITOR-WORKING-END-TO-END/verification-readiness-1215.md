# Verification readiness 1215

Read-only audit against the current repo (2026-12-15). No files were changed except this report. No builds were run.

Ticket: `T=.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PDF-ARTIFACT-EDITOR-WORKING-END-TO-END` (relative to `/Users/ueli/Documents/semio`).

## Verdict

- **Browser journey (en and de): ready.** All imports, fixtures and CLI verbs resolve. The one thing to get right is the URL: the playground serves on a random port, not 6260.
- **Third-party oracle: ready.** `journey-oracle.py` `all` mode exists and the `uv` invocation matches `command-python.ts`.
- **Ordered-map check: ready, with one unconfirmed detail.** It is a Rust unit test, not a script. The test, its fixture and its crate all exist, and the fix is in code. I did not confirm how `repo test-rust` selects the package from a bare test path.
- **Playground launch command: valid syntax.** `dev playground <variant> <react|wgpu|native> <prototype|release>` matches `stdio-pdf-1-7 react prototype`.

No broken reference sits on the path of the three checks. The broken items below are in the runbook's fallback paths, or are stale notes.

## Commands, in order

### 0. Serve the playground (prerequisite)

```sh
cd /Users/ueli/Documents/semio
SEMIO_LANGUAGE=en repo ./📜️script.ts dev playground stdio-pdf-1-7 react prototype
```

Copy the printed `http://127.0.0.1:<port>/` origin. Use it as `PDF_PANE_URL` below. Do not use the default 6260 unless you started the native host.

The round-14 status says the official route was still rebuilding the descriptor emitter. A launch on a snapshot without the Rust thumbnail fix will still produce the two thumbnail console warnings.

### 1. en and de browser journey

```sh
cd /Users/ueli/Documents/semio
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PDF-ARTIFACT-EDITOR-WORKING-END-TO-END"
PDF_PANE_URL=http://127.0.0.1:<port>/ PDF_JOURNEY_OUT=journey-<name> \
  repo capacity run --memory=2048 -- repo tools exec --light bun -- "./$T/pdf-pane-journey.ts"
echo "exit $?"
```

- No step arguments runs the 12-step default list in both locales. Passing `en de` only runs new-document.
- Output goes to `$T/🗑️generated/journey-<name>/`, with `journey.json` and `console-<step>-<locale>.log`.
- Pass condition: exit 0, every verdict `pass: true` in `journey.json`.
- Expect failures: the round-14 status records the two Details steps and the thumbnail console check as failing. Those are known open items, not readiness failures.

### 2. Third-party oracle (pymupdf and pypdf)

Run after step 1, from the repo root:

```sh
cd /Users/ueli/Documents/semio
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PDF-ARTIFACT-EDITOR-WORKING-END-TO-END"
repo tools exec --light uv -- run --no-project --with pymupdf==1.26.7 --with "pypdf[crypto]" --with fonttools python -I \
  "$T/journey-oracle.py" all "$T/🗑️generated/journey-<name>"
echo "exit $?"
```

- Same argv that `command-python.ts` builds. Alternative: `PDF_ACCEPTANCE_PYTHON=/path/to/python` with pymupdf and pypdf installed.
- Needs `~/.local/bin/uv` and network or a warm uv cache.
- Pass condition: exit 0, every saved `*.pdf` read by both readers, xref offsets exact.

### 3. Ordered-map check (Rust unit test)

```sh
cd /Users/ueli/Documents/semio
repo test-rust -- surface_context::tests::original_close_retires_the_parked_command_view_cache_before_the_registry_drops
```

- Crate: `semio-plugin-plugin-program`, from `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️builder/🔌️program/📦️packages/🦀️rust/Cargo.toml`. Its `testkit` dev-dependency is present.
- Test path: `surface_context` (`#[path]` module in `🏗️builder/🔌️program/🦀️.rs`, line 11), then `tests` (line 313 of `⚛️reactor/🪟️surfaces/🦀️.rs`), then the function.
- Pass condition: the test passes. Before the fix it panicked in `reactor.poll`.
- Unconfirmed: whether `repo test-rust` needs the package selector. The ticket's earlier examples pass the bare module path. If it fails with a selector error, add the crate name.
- The fix is present: `native.rs` lines 119 and 134 include `view_cache`.

## Journey import and reference map

| Reference | Used by | Status |
|---|---|---|
| `pdf-pane-journey.ts` | runbook, step 1 | present in ticket |
| `journey-kit.ts` | `pdf-pane-journey.ts` | present in ticket |
| `command-python.ts` | `pdf-pane-journey.ts`, `journey-kit.ts` | present in ticket |
| `journey-oracle.py` | `journey-kit.ts` (`oracle`), step 2 | present; `all`, `ops`, `thumbnail` modes exist |
| `oracle-content.py` | touch steps only (not default) | present |
| `browser-fingerprint.ts`, `core-receipts.mjs`, `editor-core-observer.ts` | `journey-kit.ts` (officialProof path) | present; exports `productFingerprint`, `editorCoreNames`, `observeEditorCores` exist |
| `🌐️pdf-browser-journey.md`, `📓️journey-step-hang.md` | doc comments | present |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🌐️browser/🧰️preparation/🟦️.ts` | `journey-kit.ts` line 27 | present; exports `ensureRepositoryBrowserPathV1` |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️tests/🧮️program-matrix/🟦️.ts` | `journey-kit.ts` line 28 | present; exports `awaitBeacon`, `clickCommandRow`, `clickUncovered`, `dismissIntroduction`, `unfoldActionsRail` |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/📦️packages/🟦️typescript/package.json` | `journey-kit.ts` line 29 | present; declares `playwright ^1.57.0`. No local `node_modules/playwright`, so resolution climbs to repo-root `node_modules/playwright`, which exists |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🌿️environment/🟦️.ts` | `preparation/🟦️.ts` (`PLAYWRIGHT_BROWSERS_PATH`) | present |
| Chromium: `.🧬semio/🦑️repo/⚡️cache/tools/ms-playwright/chromium_headless_shell-1248` | kit sets `PLAYWRIGHT_BROWSERS_PATH` to the repo cache | present |
| Fixture `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🧪️tests/🧫️fixtures/✏️edit-existing-pdf/2️⃣two-pages.pdf` | `journey-kit.ts` line 20 | present, 963 bytes |
| `📜️script.ts` (repo root) | playground command | present; routes `dev` to `DevScript` |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🟦️.ts` | playground dispatch | present; `playground` branch at lines 52 to 56 |
| `~/.local/bin/repo`, `~/.local/bin/uv`, bun at `~/Library/Caches/semio/runtimes/bun/<hash>/bun` | runbook | present |

Repo binary `~/.local/bin/repo` contains the strings `capacity run`, `--memory`, `--light`, `tools exec` and `test-rust`. I confirmed presence by string grep only, not by running it.

## Broken or stale references (with correct current path)

1. **`disk-watermark` path.** Not referenced by any of the three checks. Current location: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-watermark`. The guessed `🧰️framework/🛍️products/🦑️repo/🧹️disk-watermark` does not exist.
2. **Staged product for the native fallback.** `.cache/b/p/m/...` and `.cache/b/p/fixed.dmg` are missing from the repo and the ticket. Only `serve-pdf-native.sh` and `run-round4-journey.sh` need them. Not needed for the playground path in step 0.
3. **Runbook URL default.** The runbook and `journey-kit.ts` default `PDF_PANE_URL` to `http://127.0.0.1:6260/`. The playground serves a random port, so always set `PDF_PANE_URL` explicitly.
4. **Runbook Chromium location.** The runbook says Chromium is in `~/Library/Caches/ms-playwright/chromium_headless_shell-1248`. The kit actually sets `PLAYWRIGHT_BROWSERS_PATH` to the repo cache, which has the same build. The user cache copy is only a fallback.
5. **Runbook env table.** `PDF_JOURNEY_FIXTURES` is defined in `journey-kit.ts` but not read by `pdf-pane-journey.ts`. Harmless.
6. **`SEMIO_LANGUAGE=en`.** The journey does not read it. The playground command still sets it, which is harmless.
7. **Oracle docstring.** `journey-oracle.py` line 2 shows `uv run --offline`, while `command-python.ts` omits `--offline`. Stale docstring; the real invocation works.
8. **Ordered-map note crate name.** Correct as written (`semio-plugin-plugin-program`).

No broken import path, fixture, or CLI flag on the critical path of steps 0 to 3.

## Expected results (not readiness failures)

- Step 1: Details steps and thumbnail console check were failing in round 14 (34 of 40 passed).
- Step 1: the runbook's "42 of 42" is from round 8 and is not re-verified.
