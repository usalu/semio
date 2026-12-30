# Case files without an adapter, 29 December

Reading only: no test, build or edit of live. Two stages, both only written:
- `case-files-without-adapter-run-stage`: TypeScript, schema texts and the law; no Rust. `after: ["empty-runs-are-red-stage","capacity-neighbour-tests-stage"]` (planned-grant would be red without the second), generator `case-files-stage.py case-files-orphans.json`. **Not to be landed before section 6 is read.**
- `native-door-hands-case-files-back-stage`: the Rust change, its Rust law and a vector both read. `after` the first and `old-reds-fast-landings-stage`, generator `native-case-handback-stage.py`. Not compiled; native changes wait for another landing.

`L` = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library`.

## 1. The rule

A TypeScript file beside a feature that imports a test runner (`bun:test` or Vitest) and has no `export default defineTestAdapter(` is no adapter. It runs as the plain test file it is.

- The export is read with the existing definition, `ADAPTER_ENTRY_POINTS.typescript` (`🧪️test/🗃️oracle-registry`), and the runner with `testFileFactsV1`. No new pattern.
- A feature that no adapter of any language answers is refused with `case.unanswered`, which names it. A refusal is red.
- Vitest is included, not only Bun: the same files would otherwise stay unrun.

Callers of `testFileCaseV1` (read):

| Caller | What such a file gets now |
|---|---|
| `resolveTestFilesV1` | the file stays itself instead of becoming the feature |
| `routeTestFilesV1` | its suite if a suite table lists it, else plain Bun or its Vitest config, with that runner's budget |
| affected selection | selected as a test through the import graph; the feature is selected separately only when its folder or name is changed |
| `repo stage test`, workers, landing gates, `repo test` | all go through `repo test-file`, so the same |

### What holds with the first stage alone

| Entrance | First stage alone | Needs the second |
|---|---|---|
| `repo test-file <file>` run, `repo test`, `--affected` runs | yes | no |
| `repo stage test`, landing gates, workers | yes | no |
| `repo test-file --dry-run` (also with `--affected`) through the installed native program | **no**: it still shows such a file as the case and does not refuse an unanswered feature | yes |

The native door only answers dry runs and empty selections; every run with files goes back to TypeScript (`⌨️command/🦀️.rs`, `if !options.dry_run { if !files.is_empty() { return None; }`, read). All of this holds only once the implementation with the stage is published. The law is TypeScript only and needs no native change.

A side effect: naming a folder of these now runs the file and refuses the feature. Both are meant.

Not covered: two Go and four Rust files beside features that have tests and no adapter function. They are still cases, and are now refused by name instead of ending without a result.

## 2. "Not verified" at a landing

A test file that ends without any result does not pass a gate today. No change to the gates.

- `landTestRowsV1` (`🚉️land/🔬️gates/🟦️.ts`, stage text line 245): `notRun:"fault"` becomes a not-verified row with `fault`.
- Line 371: `passed` requires `!notVerified.some(row=>row.fault)`.
- The judged gate is then `unverified`, and `🧭️flow/🟦️.ts` line 153 counts `unverified` as failed. The landing is refused as infrastructure.

One thing does pass: a not-verified row without `fault` (unmet needs, a missing pinned tool) is recorded with the landing and does not fail the gate. `empty-runs-are-red-stage` owns what counts as "showed nothing"; I added no second definition.

## 3. The law and what the checkout holds

`🔬️test-file/🧪️tests/🥒️case-answers`: every case folder has an answering adapter or a plain test, except the listed folders; a listed folder that is no longer an exception is red too. A Python reading classifies the same folders. Route vectors cover case, suite, plain and refused.

The checkout holds 1,221 case folders: 398 in `🧰️framework`, 462 in `✏️s`, 361 in `🎓️teaching`, none in `🌎️hub`. The walk took 116 s on the busy hub.

56 folders have neither today (list in `case-files-orphans.json`, reasons in the law's fixture):
- 47 hold only the feature, 37 of them under `📕️norm`.
- 7 hold a script with its own checks: `native-renderer-outputs`, `interactivity-all-app-discovery`, `nest2d` (Python), and in `🎓️teaching` `chaos-crowd`, `shared-presence`, `reconnect-storm` and the proctor's `chaos`.
- 2 hold data only (the `jpg` and `tiff` generators).

The same fault is much wider than the ten files. 43 cases are answered by no adapter but have a TypeScript file with tests under the adapter's name, so `repo test-file` could not run them: 22 in `🎓️teaching/🏐️volleyball`, more in its site and course, a few in `✏️s`. The stage makes all of them run, so expect reds there.

## 4. The nine files

All nine import `bun:test`, export no adapter, and every import of theirs resolves (checked, not run).

| File | Runs as | Needs | By reading |
|---|---|---|---|
| `⏳️busy-funding` | suite `storage-opening-processes`, 300 s | macOS or Linux; starts `sleep` and `true`; its own lease registry folder | runnable |
| `🎛️dashboard-control` | plain Bun | `ajv`, `typescript`, SQLite | runnable |
| `📦️archive-copy` | plain Bun | `protobufjs` | runnable |
| `🧷️births` | suite `build-bazel-host`, 300 s | macOS or Linux; `node:net`, the schema validator | runnable |
| `🚦️width` | suite `build-bazel-host`, 300 s | its Python oracle; a capacity folder of its own | runnable |
| `🪟️windows` | plain Bun | `ajv`, `lodash` | runnable |
| `🧭️cli` | plain Bun | a dashboard program: `SEMIO_DASHBOARD_BIN` or an installed one; it starts a daemon | needs that program; without it expect red |
| `📣️manifest-publication` | plain Bun | nothing special | runnable |
| `📷️camera-receipt` | plain Bun | `three` | runnable |

For `🧭️cli`: it starts a daemon, so run it alone and check that it ends it.

Run each as it is today with `bun test <file>`, or with `repo test-file` once the stage is on it.

## 5. Withdrawn: "Bun deletes calls to `declare`"

I reported that. It is wrong for the pinned Bun. My trace ran from the scratch folder, where `~/.local/bin/bun` hands over to the Bun on the `PATH`, `1.3.14+0d9b296af`. That version drops the statements; the pinned `1.4.2+744846f84` keeps them, and the real Vitest scan visits 25 projects. No defect in the tree, nothing to repair, no cause of F7 (its cause is unknown) and no reason against landing. The claim about the cache server falls with it.

With the pinned Bun, ownership of the teaching files is:
- 23 are owned by their project's Vitest config (22 volleyball, 1 staffage).
- 3 course files are refused: their config does not load (`ReferenceError: require is not defined`), in a probe that loads it the way the planner does. Not run as a test.
- 2 staffage site files have no owning config: `environment-boundary` runs under plain Bun, `overview-stills` (browser) is refused.

## 6. The 43 files before their first runs

Read, not run. None of them is named in `banned-tests.md`. None starts a system service, touches the real store or `launchd`, or needs memory near 4 GB, as far as reading shows; imported product code was not followed everywhere.

| File | Tests | Suite or config, budget | What it starts | Safe on the hub |
|---|---|---|---|---|
| s: 🧬️editing | 31 | plain bun 300 s | nothing seen | yes |
| s: 🔗️facets (jpg) | 2 | plain bun 300 s | nothing seen | yes |
| s: 🧮️native-conformance | 3 | plain bun 300 s | nothing seen | yes |
| s: 🔗️facets (tiff) | 2 | plain bun 300 s | nothing seen | yes |
| s: 🌐️release | 16 | plain bun 300 s | nothing without `REWRITING_RELEASE_URL` (all skipped); with it Chromium or WebKit against that site | yes without the variable; shows nothing, so red as an empty run |
| volleyball site: ♿️accessibility | 5 | its Vitest config, 300 s | nothing; DOM | yes |
| volleyball site: 🌐️i18n | 11 | its Vitest config, 300 s | nothing seen | yes |
| volleyball site: 🎞️choreography | 15 | its Vitest config, 300 s | nothing seen | yes |
| volleyball site: 🎬️match | 12 | its Vitest config, 300 s | nothing seen | yes |
| volleyball site: 🏐️net-height | 1 | its Vitest config, 300 s | nothing seen | yes |
| volleyball site: 💾️persistence | 11 | its Vitest config, 300 s | nothing seen | yes |
| volleyball site: 📦️release | 5 | its Vitest config, 300 s | file writes into an old ticket folder **inside the checkout** | only in a stage (`repo stage test`): on the live tree it writes into the replicated tree |
| volleyball site: 📱️viewports | built in a loop | its browser Vitest config, 300 s | a loopback server and Chrome; needs a built `dist/release` | no until built; then yes, one browser |
| volleyball site: 🗺️routes | 10 | its Vitest config, 300 s | nothing seen | yes |
| volleyball site: 🛟️stale-chunk | 6 | its Vitest config, 300 s | nothing seen | yes |
| volleyball: 🎞️clip-contract | 18 | its Vitest config, 300 s | rewrites fixtures only with `VOLLEYBALL_WRITE_FIXTURES` | yes; never set that variable |
| volleyball: 🎞️snapshot | 14 | its Vitest config, 300 s | nothing seen | yes |
| volleyball: 🎥️camera | 24 | its Vitest config, 300 s | nothing seen | yes |
| volleyball: 🎬️rally | 32 | its Vitest config, 300 s | writes fixtures only with `VOLLEYBALL_WRITE_FIXTURES` | yes; never set that variable |
| volleyball: 🏐️attack-support | 4 | its Vitest config, 300 s | nothing seen | yes |
| volleyball: 🏐️ball-flight | 26 | its Vitest config, 300 s | nothing seen | yes |
| volleyball: 📚️content | 7 | its Vitest config, 300 s | `uv run` for a Python oracle: a venv below `~/Library/Caches/semio`, may download packages | yes, with network and a write outside its folder |
| volleyball: 🔄️rotation | 33 | its Vitest config, 300 s | nothing seen | yes |
| volleyball: 🖼️scene2d | 10 | its Vitest config, 300 s | writes its golden file **into the source tree** when it is missing or `UPDATE_GOLDEN` is set; it exists today | yes while the golden file is there and the variable unset |
| volleyball: 🧊️scene3d-canvas | 9 | its Vitest config, 300 s | nothing seen | yes |
| volleyball: 🧊️scene3d | 19 | its Vitest config, 300 s | nothing seen | yes |
| volleyball: 🧍️figure-sampler | 24 | its Vitest config, 300 s | nothing seen | yes |
| course: 🎬️clips | 6 | refused: its Vitest config does not load | nothing seen | yes |
| course: 🐾️pet-cast | 33 | refused: its Vitest config does not load | nothing seen | yes |
| course: 📖️assignment-pdfs | 8 | refused: its Vitest config does not load | two loopback servers, closed in `finally` | yes |
| staffage site: 🌡️environment-boundary | 2 | plain Bun, 300 s (no owning config) | nothing seen | yes |
| staffage site: 🖼️overview-stills | 2 | refused: no owning Vitest config (browser) | a loopback server and Chrome plus WebKit, closed in `finally` | yes if the browsers are installed; two browsers |
| staffage: 🦔️coarse-animal-scales | 2 | its Vitest config, 300 s | nothing seen | yes |
| 📷️camera-receipt | 3 | plain bun 300 s | nothing seen | yes |
| 📦️archive-copy | 5 | plain bun 300 s | nothing seen | yes |
| 📣️manifest-publication | 3 | plain bun 300 s | nothing seen | yes |
| 🧭️cli | 3 | plain bun 300 s | **a dashboard daemon** and `bun` tasks below it, a loopback port; uses the installed dashboard program and the real environment | **no, not before you have read the line below** |
| 🪟️windows | 4 | plain bun 300 s | nothing seen | yes |
| ⏳️busy-funding | 23 | suite storage-opening-processes 300 s | `sleep` (it ends it itself), `ps`; its own lease registry | yes |
| 🛰️planned-grant | 6 | suite build-host-capacity 300 s | nothing; a capacity folder of its own, made-up host values | yes (lean-builds is repairing it) |
| 🚦️width | 3 | suite build-bazel-host 300 s | nothing; its own capacity folder | yes |
| 🧷️births | 4 | suite build-bazel-host 300 s | a local socket server inside the test | yes |
| 🎛️dashboard-control | 15 | plain bun 300 s | nothing seen | yes |

**`🧭️cli` and its daemon: it does not end it in every case.** `afterAll` runs `daemon stop`, waits 5 s and kills the daemon, also after a failed test or a failed `beforeAll`. It does not when:
- the test process is killed (budget, cancel): `afterAll` never runs;
- the daemon hangs: `daemon stop` is a `spawnSync` without a time limit, so the hook cannot time out;
- the daemon is killed without stopping its tasks: the `serve` task is a `bun` process with an endless timer and can outlive it. I did not verify that `daemon stop` ends running tasks.
