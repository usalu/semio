# 🔬 Site pipeline runbook, 2026-11-27 (read-only audit)

Scope: the path from 33 confirmed release receipts to a verified CDN tarball of at most 1 GB. Nothing was edited, built or run. Sources are the scripts in this ticket and the reports `📊️release-verification-current.md` (last entry 08:20 on 27 Nov), `📊️status-2026-11-26.md`, `🔬️browser-acceptance-1126.md`, `📦️strict-cdn-acceptance.md` and `🔬️cdn-final-steps-audit.md`.

Set once:

```
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️17/MIT-BESTAND-DEMONSTRATOR-CDN-REDEPLOY-READINESS"
ROOT="/Users/ueli/Documents/semio"
cd "$T"
```

## Status check before starting

- `ls "$T/🗑️generated/confirmed" | wc -l` returns **31**, not 33. Missing: `energy.json` and `fem.json` (both main components).
- A queue is running now: `native-queue.sh energy` (pid 44999, `queue-driver-1127r.log`). FEM has no run in progress in the reports.
- Do not start the pipeline until `release-receipts.py verify` passes, which means 33 files.

## 1. Commands in order

Step 0, roster check (expect 33):

```
ls "$T/🗑️generated/confirmed" | wc -l
```

Step 1, release verify, prepare, and site chain. `native-final.sh` runs the receipt verify, release-sessions check, browser-support and demonstrator-prepare steps, then `exec`s `native-site-verify.sh`:

```
MEM=4096 bash ./native-final.sh 2>&1 | tee "$T/🗑️generated/native-final.log"
```

Use the explicit form if the prepare steps already ran for the current sources:

```
MEM=4096 bash ./native-site-verify.sh 2>&1 | tee "$T/🗑️generated/native-site-verify.log"
```

`native-site-verify.sh` runs these in order:

1. Takes the lock `🗑️generated/native-site-build.lock`.
2. `release-receipts.py status`.
3. `MEM=... native-wasm.sh site`, which runs the Vite build.
4. `captured-site.py` resolves the output directory and prints `SITE <path>`.
5. `verify-flow-browser.mjs --site "$OUT" $ROOT/.cache/b/p/m/browser/release/flow`.
6. `renderer-diagnostic-assets.ts --inventory`, then `verify-renderer-http.py "$OUT" <support>`.
7. `accept-site.py "$OUT"`, the browser acceptance.
8. `package-site.py "$OUT" $ROOT/.cache/deploy $T/🗑️generated/static-accepted.sha256`.

Step 2, pick up the output directory from the `SITE` line:

```
OUT="$(grep '^SITE ' "$T/🗑️generated/native-final.log" | tail -1 | cut -c6-)"
```

Step 3, archive verify (the packager already runs this, but it can be rerun alone):

```
ARCHIVE="$(ls -t "$ROOT/.cache/deploy"/site-*.tar.gz | head -1)"
repo tools exec --light python -- -I "$T/verify-release-archive.py" "$ARCHIVE" "$T/🗑️generated/static-accepted.sha256"
```

Expected output: `Verified <N> files and <M> bytes in the release archive`.

Step 4, size check on the tarball. The packager does not check this:

```
stat -f %z "$ARCHIVE"
```

Must be at most 1000000000 bytes.

Standalone alternatives, if a later step needs rerunning:

- Acceptance from the last native capture: `repo tools exec --light python -- -I "$T/accept-site.py"` (no argument, reads `🗑️generated/native-site.log`), or `bash "$T/accept-site.sh" [port]`.
- Packaging: `bash "$T/package-site.sh" "$OUT" "$ROOT/.cache/deploy" "$T/🗑️generated/static-accepted.sha256"`.

Environment variables:

- `MEM`: the wrapper default is 3000 in both `native-site-verify.sh` and `native-wasm.sh`. Set `MEM=4096` explicitly.
- `NATIVE_SITE_RUN_LOG`: set by `native-site-verify.sh`. Only needed for a standalone `native-wasm.sh site`.
- `BS_MEM`: only for `browser-suites.sh`, default 2500. Not used by the release path.
- `PACKAGE_PYTHON`: mentioned in the older audit only. The current packager does not read it.

## 2. Inputs and outputs

| Step | Inputs | Outputs |
|---|---|---|
| Receipt verify (`release-receipts.py verify`) | `$ROOT/.cache/b/p/m/browser/release/modules`, `🗑️generated/confirmed/*.json` | Pass or fail. Fails on any missing module. |
| Prepare (`native-final.sh`) | Source tree, `native-lanes.sh` | `🗑️generated/done/demonstrator-prepare` marker. Refreshed runtime and browser support. |
| Site build (`native-wasm.sh site`) | `♻️mit-bestand/🧺️demonstrator`, confirmed release modules | Vite output at `$ROOT/.cache/b/p/m/vite/release/<hash>/out`. Log copied to `🗑️generated/native-site.log`. |
| `captured-site.py` | Build log | Exactly one captured release directory. Printed as `SITE <path>`. |
| Flow and renderer checks | `$OUT`, `$ROOT/.cache/b/p/m/browser/release/flow`, renderer inventory | Pass or fail. |
| Acceptance (`accept-site.py`) | `$OUT`, roster from `🧩️runtime/🧫️cases.json`, `probe-cdn-marketplace.cjs` | Run directory `🗑️generated/cdn-<random>/` with `before.sha256`, `after.sha256`, `origin.log`, `playwright.json`, `behaviours.json`, `marketplace.log`, `actor-activation.log`, `flow-operators.log`. On success: `🗑️generated/static-accepted.sha256`. |
| Packaging (`package-site.py`) | `$OUT`, accepted manifest | `$ROOT/.cache/deploy/site-<UTC timestamp>.tar.gz` |
| Archive verify (`verify-release-archive.py`) | Archive, accepted manifest | Stdout line with file count and byte total. |

The accepted manifest is cleared at the start of each acceptance run. It is written only after coverage and origin checks pass, and only if the site manifests before and after Chromium are identical.

## 3. Acceptance coverage

- Total: **96 executions**, which is 52 baseline plus 44 behaviour. Both are asserted against the roster before Chromium starts.
- Per locale: baseline 26 cases (8 of them pane boots), behaviour 22 cases. Both English and German.
- Apps covered in the baseline: all pane boots (Generator, Koordinator, Aggregator, Aussuchen, Bearbeiten, Energie, Verfolgen, Statik) plus editing, undo and redo, language switch, and overview.
- Behaviour suite: the CAD and Process extension cases (4 restored in the release run), Verfolgen route, Statik model edit, Flow operators, Workshop, and others.
- Earlier reports said 42 behaviour cases. Later reports say 44. Use the runtime roster, not the old count.

Known failing cases. These come from the 26 Nov browser run on the old guests, and the 25 Nov diagnostic. They are not verified on a rebuilt site:

- Koordinator boot and live language switch: CAD guest does not answer `Set Active Example`.
- Generator boot and undo/redo: empty preview, `[DEBUG]` output from the stale Procedural and Flow engine.
- Aussuchen boot, Bearbeiten boot, Aussuchen undo/redo: `[DEBUG] big work quote` console output from the stale Sourcing component.
- Aussuchen preview: the staged descriptor lacks the `rows` interaction. The authored one has it.
- Energie run/cancel: wasm trap `terminal_is_empty` in `run-job`.
- Statik undo/redo: stuck at `Analysis queued`, because FEM was not rebuilt.
- Verfolgen undo/redo, Koordinator and Aggregator undo/redo: selector problems. The 25-27 Nov test edits claim to fix these, but nothing has rerun them on the new build.

At the 26 Nov browser run, 20 of 52 baseline cases had run, with 10 passing and 10 failing.

Requirement for release: a complete pass on the exact candidate. The 25 Nov diagnostic gave 28 passes and 24 failures in 52 cases, so no complete pass has been recorded yet.

## 4. Runtime and memory

Reported figures only. Anything marked estimate is my extrapolation.

- Vite site build: about 12 s bundling, per the 26 Nov run. Map-tile cache needs network on first build.
- Browser acceptance, baseline 52 cases: 61 min 43 s (25 Nov, stale guests, one worker). Earlier run: 14.7 min.
- Browser acceptance, 96 cases: estimate 1.5 to 2.5 h, since behaviour cases are added. The reports say stale-guest failures cost about 2 min each.
- Packaging: the 21 Nov audit estimates several minutes for `tar -czf`. The archive is re-read for verification, so expect the same again.
- Memory per step, as coded:
  - Site build capacity grant: `MEM`, set to 4096.
  - Acceptance browser run: 4096, hardcoded in `accept-site.py`, not taken from `MEM`.
  - Marketplace probe: min(4096, 2048) = 2048.
  - Actor activation probe: 2048.
  - Flow operators: 2048, `--jobs=1`.
  - Browser suites via `browser-suites.sh`: `BS_MEM`, default 2500.
- Host: 16 GB RAM, with about 4 GB headroom from the memory warden (26 Nov). The build and browser steps are memory-bound and must run one at a time.
- Disk: 19 GiB free now (`df`). The 24 Nov preflight estimated 4 to 5 GiB extra for build plus packaging. The archive will be about 0.6 to 0.8 GB.
- Output size: the last measured candidate is 826,856,511 bytes in 2,103 files (27 Nov, 21 extensions present, 32 cores). Headroom under 1,000,000,000 bytes is about 173 MB. Stdio and rebuilt components will change this. Re-measure.

## 5. Missing or stale prerequisites

1. **Roster incomplete.** 31 of 33 receipts are present. Energy is compiling now. FEM still needs a run.
2. **`cdn-final-steps-audit.md` is stale.** It describes `VERIFY_QUEUE_RECEIPTS=1`, `verify-static.sh`, a `ps -p 51044` precondition, a 32-module roster, and `MEM=4096` as default. The current `native-site-verify.sh` contains none of the flag. Its roster is 33. Do not follow that audit's command list.
3. **`site-build-preflight-1125.md` is stale.** Its live `overlay-serve.mjs` (pid 37114) is no longer running. Its 32-module roster is out of date.
4. **Old candidate.** `.cache/b/p/m/vite/release/5dc1b077e86de2aa/out` (25 Nov) is the one the 26 Nov acceptance ran against. The new build creates a new release directory. `captured-site.py` fails if it finds more than one captured directory in a log, so do not run two builds in one log.
5. **Default MEM is 3000** in `native-site-verify.sh` and `native-wasm.sh`. The reports use 4096. Set it explicitly.
6. **Browser memory is hardcoded.** `accept-site.py` uses 4096 regardless of `MEM`, and `browser-suites.sh` uses `BS_MEM` (2500). These are separate knobs.
7. **Python outside `repo`.** `native-wasm.sh` calls `python3` directly for `captured-site.py` and the receipt issue step. The rest of the chain uses `repo tools exec --light python`. This breaks the repo rule and the cross-platform goal.
8. **Tarball size is not checked.** `package-site.py` checks unpacked bytes (`size + manifest`) against 1e9. The archive size is not asserted. Check with `stat` (step 4).
9. **`browser-suites.sh` masks failures.** It ends each run with `|| true`. Use `accept-site.py` as the gate. `summarize-browser-suites.py` reads only `bs-*.log` from `browser-suites.sh`, not the acceptance run directory.
10. **Two case sources.** `verify-boot-matrix.py` reads `🔨️modules/🧪️e2e/📁️artifacts/🧫️cases.json` (last changed 21 Nov). The runtime roster is `🧩️runtime/🧫️cases.json`. Check that they agree before the run.
11. **Hardcoded paths.** `release-receipts.py` finds the repo root by `parents[7]`. Moving the ticket breaks it. `accept-site.py` and `package-site.py` discover the root from `📋️project.json` and are safer.
12. **Shipped test fixtures.** The 21 Nov audit found 22 `🧪️tests/` paths in the Vite output. The 25 Nov candidate has none. Confirm on the new output.
13. **Host name.** The CNAME is `demonstrator.entwerfen.mit-bestand.de`, read from `🧩️runtime/🔣️.json`. `verify_site_entry` checks it.
14. **Absolute routes.** Runtime strings use absolute paths such as `/mesh` and `/vt`. This is fine for a root-domain CDN. It breaks any subpath deployment. The 21 Nov audit raised this. Unverified for the current build.

## Environment checks

- The `native-wasm.sh` ROOT resolves to `/Users/ueli/Documents/semio` (7 levels up). This is correct.
- Disk: 19 GiB free on `/System/Volumes/Data`.
- `.cache/deploy/site-20261125T134801Z.tar.gz` (597 MB) is the fallback archive from 25 Nov. Its 10 of 16 strict boots make it unfit for release.
