# Native CAD Chrome qualification preflight

All browser drivers selected by `production/qualify-candidate.mjs` exist. The production selector verifies the on-disk native receipt before and after the full serial browser matrix. Each gate then runs in its own child. Browser execution was intentionally deferred until the actual native artifacts are available.

## Release-run details that affect interpretation

- Clear fixture overrides before the production launch. The runner merges the caller environment into every child. In particular `CAD_IMPORT_VERIFY_ONLY=1` takes precedence over `CAD_CANCEL_FIXTURE` on line 10 of `production/import-cancel-accepted-run.mjs`. Its verify-only branch at line 294 can make both production cancellation gates exit successfully without attempting cancellation. The requested cancellation runs should log the scene fixture and actual cancel result. Inherited `CAD_CANCEL_WAIT_PROGRESS`, `FRESH_DUPLICATE`, `PROFILE` and `KEEP` can also alter intended workload, timing or output.
- A child with a pending Chromium command can stall the entire serial qualifier. `qualify-candidate.mjs:88` awaits the child exit without a per-gate deadline. Some child operations have individual browser limits, but script-side evaluations such as the extension route checks use bare browser fetches. A last “Browser gate … starting” without the matching exit identifies the owning driver. The monitored run log carries these boundaries even before a gate has printed its final JSON.
- Extension-runtime success attests expected descriptors being fetched during activation and separate executable-factory verification. It prints page/console errors without using those errors to set failure. The separate extension-inspector gate enforces its own zero-error check while reading the rendered statistics. Preserve the extension-runtime JSON error list in qualification evidence, especially if only that gate is repeated.
- A rerun with a named gate skips the production branch’s whole-roster verification and shared strict environment. Supply the strict settings explicitly and verify the same immutable directory before and after a diagnostic rerun. The diagnostic remains a named-gate result.

## Commands for the eventual guarded browser session

The shell example removes diagnostic variables and explicitly chooses the Chrome channel. It has not been run.

```sh
unset CAD_IMPORT_VERIFY_ONLY CAD_CANCEL_WAIT_PROGRESS FRESH_DUPLICATE PROFILE KEEP
CAD_BROWSER_CHANNEL=chrome repo tools exec -- bun --   "$ticket/production/qualify-candidate.mjs" "$stage" "$release" "$core_sha" production
```

For a blocked individual gate, use its name from the last started line. Repeat the Python receipt check after it returns.

```sh
repo tools exec --light python -- -I "$ticket/production/verify-cad-native-site.py"   "$stage" --require-extensions
CAD_BROWSER_CHANNEL=chrome CAD_REQUIRE_EMPTY_NEW=1 CAD_PREVIEW_HOPS=0 CAD_PREVIEW_CONFIRM_DIAGNOSTIC=0 repo tools exec -- bun --   "$ticket/production/qualify-candidate.mjs" "$stage" "$release" "$core_sha" "$gate"
```

The cache-pause gate’s fixed fail points are 15 seconds for the Cache Storage hook and two seconds for clicking Pause after the hook. If that gate alone fails, distinguish which step timed out before interpreting the result. Resource timing startup and trusted tool prompt tests report individual figures after they finish. A timeout before they print does not establish a timing regression without further instrumentation.

## Strict production environment isolation

Production now discards the audited gate behavior, diagnostics, suite filters, and identity inputs before applying its explicit defaults and the selected gate's arguments. It keeps configured browser and build tooling values. The inherited variable comparison is case-insensitive for Windows and the Bun child disables its own automatic dotenv loading. A direct named diagnostic gate still accepts its caller's diagnostic inputs.

The neutral fixture at `production/fixtures/qualification-child-environment.json` covers scene cancellation, active cancellation, OBJ verify-only, the independent large and stress cases, named pointer suites, and direct diagnostic execution. The Bun test spawns a trivial process against a disposable dotenv file and checks that its false-pass flags are loaded only for the direct diagnostic run. The same fixture passed independently under Node.

- Bun passed all eight tests in `20261229T203015377Z-55686-ozwbsm`.
- Node passed all seven shared cases in `20261229T203016195Z-55748-c29fk8`. It skipped the Bun-specific process test.
- Node parsed `qualify-candidate.mjs` successfully in `20261229T203016481Z-55455-7a0mxd`.

No real browser, native build, or staged qualification ran.

## Cancellation and hard timeout ownership

The current production launcher waits directly for each gate's `Bun.spawn` child. It has no signal forwarding, deadline, or shared browser handle of its own. Gate scripts use both the shared `production/checks-lib.mjs` launch and independent Chromium launches. Their normal cleanup enters Playwright when the script can continue executing.

Installed Playwright 1.64.1 establishes a separate browser process group on macOS and Linux (`node_modules/playwright-core/lib/coreBundle.js:10023–10036`). It defaults to handling interrupt, terminate, and hangup, and owns a force-close operation for its browser group or Windows tree (`coreBundle.js:9980–10145,41210–41225`). The gate's JS must still be able to run these handlers. Killing only the gate with SIGKILL prevents the handlers from running.

The managed native tool runner signals and waits its original Unix group (`🧰️framework/🔨️modules/🏃️process/🪓️termination/🎟️admitted/🐧️unix/🦀️.rs:34–89`). Its abandoned-group sentinel works at that same scope and the separate orphan sweep is limited to Rust build executables (`🪓️termination/🧬️schema/🔣️.json:8–10`). The managed Windows route uses a Job Object and waits for its enrolled tree, but that does not supply the missing POSIX browser custody. Neither `repo tools exec --help` nor `repo capacity run --help` declares a per-gate deadline.

The shared TS ownership helper can stop separately grouped Chrome descendants when called against a still-live gate, before ancestry is lost (`🪓️termination/🟦️.ts:31–49,69–88,176–204`). A gate-only registration with the repo parent-death sentinel cannot guarantee this on forced launcher shutdown. The sentinel snapshots when it stops a registration, potentially after the gate has exited and its separately grouped Chrome has been reparented (`🪓️termination/🧹️reaper/📜️script.ts:21–54`). The generic test budget wrapper uses that same child registration. Bun's `--no-orphans` help entry gives no browser-specific custody evidence.

The next safe implementation boundary is browser-launch custody. Playwright exposes an owned process and a force-close API through `BrowserServer.process()` and `BrowserServer.kill()` (`node_modules/playwright-core/types/types.d.ts:20715–20759`). A shared launch path would have to enroll that browser identity while live, before reporting readiness, and keep it available to a surviving supervisor as well as closing it normally. Its acceptance should use disposable process trees covering a separately grouped grandchild, an unrelated process, cancellation, and forced parent or gate exit. Gate-specific deadlines would require an explicit policy that accounts for known slow imports or replay.

No watchdog or cleanup behavior changed in this audit. For current runs, the last named gate log is the narrowest recovery point. Use the managed foreground interrupt first so the script can reach Playwright's own shutdown, confirm the owned browser exited, and use the exact named rerun above. A parent exit alone does not establish that the detached browser is gone.

Source and help receipts `20261229T203851296Z-84533-rkd143`, `20261229T203905672Z-85556-fyx8cb`, `20261229T203913639Z-86107-96wr1q`, and `20261229T203937374Z-88196-wgkbo1`. No browser or build was launched.
