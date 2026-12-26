# 🧪 Wide run triage — 2026-12-26

**Scope.** Snapshot `results-snapshot-064840.jsonl` of `wide-run-b/results.jsonl` taken 06:48:39 (899 verdicts: 718 passed, 180 failed, 1 no-result). The run was **still running** (about 38 files queued at 06:48, see `drive-2026-12-26.log`); verdicts written after the snapshot are not in this table.

**Method.** For each `failed` verdict: the batch `.err` log is split on the `[test-file] i/n <file>: failed|passed` markers; the block before a file's own marker is that file's output. The first error is the first `error:` / `*Error` / `Expected` line of that block; `(fail)` lines give the failing test. Timing = a failing test that ran 60 s or more (`[60001ms]`, `[120002ms]`), or a wait/load message. The batch `.out` `fault` text names only the first failure of the whole batch, so it was not used per file.

**Excluded / not excluded.**
- Worthless verdicts (`silent-test-worthless-verdicts-2026-12-26.tsv`, g1-m02 / g1-m11, bazel missing): none of the 180 failing verdicts has the same worker as a TSV line, so nothing is removed. 36 failing files do appear in the TSV on another worker; they are kept and marked.
- Files with no `(fail)` line: 32 files, listed in the last section as "no evidence".
- No file ran twice: each file has one row in `results.jsonl` and one in `results-with-silent.jsonl`, which agrees.

**Counts (failed with a real failing test).** (1) environment: 9 · (2) timing/load: 9 · (3) real defect: 28 · (4) unknown: 102 · no evidence: 32. Total failed verdicts: 180.

**Stage check.** `common-batch-5a-stage` (164 files), `common-batch-5b-stage` (73), `silent-test-stage` (28) were matched against each failing test file (exact path) and against its module directory. No stage adds the missing exports listed in note 2. Stage matches are "may", not "does": the stage has not been run here.

## (1) Environment of the worker — 9 files

| test file | worker | first error | suspected module | stage that may already fix it |
|---|---|---|---|---|
| `⚡️caching/🦀️cargo/🗃️unit-cache/🛰️fleet/🧪️tests/🪈️bounded/🟦️.ts` | g1-m02 | “error: cost/fifo: SystemError: spawnSync /Users/ueli/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12…” | `⚡️caching/🦀️cargo/🗃️unit-cache/🛰️fleet (module dir)` | none |
| `⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc/🧪️tests/🧵️host-relief/🟦️.ts` | g1-m02 | “error: 30 GiB free of 500 GiB: the 10% share is the floor” | `⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc (module dir)` | none |
| `🏗️build/🚧️limits/👷️worker-class/🧪️tests/🟦️.ts` | g1-m07 | “error: expect(received).toBe(expected) \| Expected: 15360 \| Received: 15872” | `🏗️build/🚧️limits/👷️worker-class (module dir)` | none |
| `🏗️build/🧹️cache-gc/🧪️tests/💰️budget/🟦️.ts` | g1-m07 | “error: The budget of 9.00 GiB is below the floors of the stores (11.09 GiB)” | `🏗️build/🧹️cache-gc (module dir)` | none |
| `⚡️caching/🦀️cargo/🗃️unit-cache/🧪️tests/🏖️scratch/🧪️tests/🟦️.ts` | g1-m11 | “error: expect(received).toContain(expected) \| Expected to contain: "semio-scratch-leak-wrapper" \| Received: "error: rustup could not choose a versio…” | `⚡️caching/🦀️cargo/🗃️unit-cache (module dir)` | test file in common-batch-5a, common-batch-5a-stage; module dir in common-batch-5a, common-batch-5a-stage |
| `⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc/🧪️tests/🟦️.ts` | g1-m11 | “error: rustc failed: No space left on device (os error 28)” | `⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc (module dir)` | none |
| `🏗️build/🦀️rust-change/🧪️tests/📜️manifest/🟦️.ts` | g1-m11 | “error: before-identical: warning: unused config key unstable.build-dir-new-layout in /Users/ueli/.l/3f08/s/repo/.cargo/config.toml” | `🏗️build/🦀️rust-change (module dir)` | none |
| `🏗️build/🦀️rust-change/🧪️tests/🔒️lock/🟦️.ts` | g1-m11 | “error: warning: unused config key unstable.build-dir-new-layout in /Users/ueli/.l/3f08/s/repo/.cargo/config.toml” | `🏗️build/🦀️rust-change (module dir)` | none |
| `🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🎯️placement/🧪️tests/🟦️.ts` | g1-m21 | “error: expect(received).toBe(expected) \| Expected: "valid names: g1-m03, g1-m12 (a short name such as m03 is accepted when it is unique)" \| Received…” | `🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🎯️placement (module dir)` | none |

## (2) Timing or load — 9 files

| test file | worker | first error | suspected module | stage that may already fix it |
|---|---|---|---|---|
| `⚡️caching/🦀️cargo/🗃️unit-cache/🛰️fleet/📤️uploader/🧪️tests/🚫️denied/🟦️.ts` | g1-m02 | “output cut (no error line in output)” | `⚡️caching/🦀️cargo/🗃️unit-cache/🛰️fleet/📤️uploader (module dir)` | module dir in common-batch-5a, common-batch-5a-stage |
| `🏗️build/🌡️host-capacity/🧪️tests/🌱️grow/🟦️.ts` | g1-m02 | “error: [capacity] run waited 0 s in the machine queue for memory before it started; that time is not part of the work that follows” | `🏗️build/🌡️host-capacity (module dir)` | none |
| `🏗️build/🌐️remote-execution/🚀️offload/🧪️tests/⏱️timeouts/🟦️.ts` (also worthless TSV verdict on g1-m02) | g1-m07 | “error: expect(received).toMatchObject(expected)” | `🏗️build/🌐️remote-execution/🚀️offload (module dir)` | none |
| `🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🌲️process-tree/🔬️sample/🧪️tests/🟦️.ts` (also worthless TSV verdict on g1-m02) | g1-m07 | “output cut (no error line in output)” | `🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🌲️process-tree/🔬️sample (module dir)` | none |
| `🏗️build/🌐️remote-execution/🚀️offload/🧪️tests/🌐️cluster/☁️fleet-store/🟦️.ts` (also worthless TSV verdict on g1-m02) | g1-m15 | “error: both workers report headroom” | `🏗️build/🌐️remote-execution/🚀️offload (module dir)` | none |
| `🏗️build/🌐️remote-execution/🚀️offload/🧪️tests/🌐️cluster/🔏️signed-fleet/🟦️.ts` (also worthless TSV verdict on g1-m02) | g1-m15 | “error: both agents report headroom {"version":1,"service":"semio-remote-execution","wallMs":1798263516347,"expireSeconds":15,"machines":[],"refusals":…” | `🏗️build/🌐️remote-execution/🚀️offload (module dir)` | none |
| `🏗️build/🌐️remote-execution/🚀️offload/🧪️tests/🌐️cluster/🟦️.ts` (also worthless TSV verdict on g1-m02) | g1-m15 | “error: both machines report their load” | `🏗️build/🌐️remote-execution/🚀️offload (module dir)` | none |
| `🏗️build/📏️incremental/🏎️bench/🛰️fleet/🧪️tests/🟦️.ts` | g1-m21 | “error: The fleet scenario offload-pressure failed (exit 1): RepoError: failed build.incremental.timed-out-waiting-for {"what":"the worker to report it…” | `🏗️build/📏️incremental/🏎️bench/🛰️fleet (module dir)` | none |
| `🏗️build/🧭️invocation/🧪️tests/🌐️single-service/🟦️.ts` | g1-m21 | “output cut (no error line in output)” | `🏗️build/🧭️invocation (module dir)` | none |

## (3) Real defect in code or test — 28 files

| test file | worker | first error | suspected module | stage that may already fix it |
|---|---|---|---|---|
| `⚡️caching/🦀️cargo/🗃️unit-cache/🛰️fleet/📤️uploader/🚧️gate/🧪️tests/🟦️.ts` | g1-m02 | “TypeError: valid is not a function. (In 'valid(gate)', 'valid' is undefined)” | `⚡️caching/🦀️cargo/🗃️unit-cache/🛰️fleet/📤️uploader/🚧️gate (module dir)` | none |
| `⚡️caching/🦀️cargo/🗃️unit-cache/🛰️fleet/📤️uploader/🛡️image/🧪️tests/🟦️.test.ts` | g1-m02 | “error: A test reached the live repository store of the checkout /Users/ueli/.l/3f08/s/repo-3; give it a private repository workspace (privateRepositor…” | `⚡️caching/🦀️cargo/🗃️unit-cache/🛰️fleet/📤️uploader/🛡️image (module dir)` | none |
| `⚡️caching/🦀️cargo/🗃️unit-cache/🛰️fleet/📮️registry/🧪️tests/🟦️.ts` | g1-m02 | “TypeError: The "paths[0]" property must be of type string, got undefined” | `⚡️caching/🦀️cargo/🗃️unit-cache/🛰️fleet/📮️registry (module dir)` | none |
| `🏗️build/🌡️host-capacity/🧪️tests/🛑️cancellation/🗓️scheduler.test.ts` | g1-m02 | “TypeError: undefined is not an object (evaluating 'job.runner')” | `🏗️build/🌡️host-capacity (module dir)` | none |
| `🏗️build/🏛️sealed/🧪️tests/🔗️import-closure/🟦️.ts` | g1-m02 | “error: expect(received).toEqual(expected)” | `🏗️build/🏛️sealed (module dir)` | none |
| `🏗️build/🔬️test-file/🧪️tests/🟦️.ts` | g1-m02 | “error: subtree.usage is unused” | `🏗️build/🔬️test-file (module dir)` | test file in silent-test, silent-test-stage; module dir in silent-test, silent-test-stage |
| `🏗️build/🔬️test-file/🧭️runner/🧪️tests/🟦️.ts` | g1-m02 | “error: test files that match no rule, several rules, or carry a stale exception, whoever owns them” | `🏗️build/🔬️test-file/🧭️runner (module dir)` | none |
| `🏗️build/🔬️test-file/🧰️needs/🧪️tests/🔒️checkout-laws/🟦️.ts` | g1-m02 | “error: reads the git index without declaring tracked-checkout” | `🏗️build/🔬️test-file/🧰️needs (module dir)` | module dir in silent-test, silent-test-stage |
| `🏗️build/🔬️typecheck/🧪️tests/🟦️.ts` | g1-m02 | “error: expect(received).toEqual(expected)” | `🏗️build/🔬️typecheck (module dir)` | none |
| `⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🧱️component/🧪️tests/🔁️lane-retry/🟦️.ts` (also worthless TSV verdict on g1-m02) | g1-m07 | “ReferenceError: componentOriginIdentityV1 is not defined” | `⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🧱️component (module dir)` | none |
| `🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/📐️policy/🧪️tests/required-argument.test.ts` (also worthless TSV verdict on g1-m02) | g1-m07 | “RepoError: invalid build.remote-execution.declared-remote-operation-text-required {"key":"fault.required-argument"}” | `🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/📐️policy (module dir)` | none |
| `🏗️build/🌐️remote-execution/🛰️sidecar/⏸️release-yield/🧪️tests/🟦️.ts` | g1-m07 | “error: A test reached the live repository store of the checkout /Users/ueli/.l/3f08/s/repo; give it a private repository workspace (privateRepositoryW…” | `🏗️build/🌐️remote-execution/🛰️sidecar/⏸️release-yield (module dir)` | none |
| `🏗️build/🌡️host-capacity/🧹️disk-recovery/🖼️image-slack/🧪️tests/🟦️.ts` | g1-m07 | “TypeError: Spread syntax requires ...iterable not be null or undefined” | `🏗️build/🌡️host-capacity/🧹️disk-recovery/🖼️image-slack (module dir)` | none |
| `🏗️build/🌡️host-capacity/🧹️disk-watermark/🧪️tests/🟦️.ts` | g1-m07 | “error: a futile hard reclaim retries after the short hard cool-down” | `🏗️build/🌡️host-capacity/🧹️disk-watermark (module dir)` | none |
| `🏗️build/🚀️bootstrap/⌨️cli/🧪️tests/🟦️.ts` | g1-m07 | “TypeError: The first argument must be of type string or an instance of Buffer, ArrayBuffer, or Array or an Array-like Object. Received undefined” | `🏗️build/🚀️bootstrap/⌨️cli (module dir)` | none |
| `🏗️build/🧹️cache-gc/🧪️tests/🎭️stage-overlays/🟦️.ts` | g1-m07 | “TypeError: undefined is not an object (evaluating 'area.root')” | `🏗️build/🧹️cache-gc (module dir)` | none |
| `🏗️build/⌨️command/🧪️tests/chain-probe.test.ts` | g1-m11 | “TypeError: path must be a string or a file descriptor” | `🏗️build/⌨️command (module dir)` | none |
| `🏗️build/⚙️operations/🧪️tests/🛗️requires/🟦️.ts` | g1-m11 | “error: expect(received).toEqual(expected) \| Expected to contain: "buildOperationRequiresV1(command)" \| Received: "import type{RepositoryCommandConte…” | `🏗️build/⚙️operations (module dir)` | none |
| `🏗️build/🌡️host-capacity/🛂️admission/🧪️tests/🟦️.ts` | g1-m11 | “error: run-record is classified exactly once” | `🏗️build/🌡️host-capacity/🛂️admission (module dir)` | none |
| `🏗️build/🌡️host-capacity/🧪️tests/📈️memory-fit/🟦️.ts` | g1-m11 | “error: seed 5” | `🏗️build/🌡️host-capacity (module dir)` | none |
| `🏗️build/🏛️sealed/🧪️tests/🛟️fallback/🟦️.ts` | g1-m11 | “error: expect(received).toMatchObject(expected) \| Expected to contain: "no stored generation is intact" \| Received: "The live build tool cannot load…” | `🏗️build/🏛️sealed (module dir)` | none |
| `🏗️build/📖️texts/🧪️tests/🟦️.ts` | g1-m11 | “error: remote-execution.fleet-observation-timed-out is unused” | `🏗️build/📖️texts (module dir)` | none |
| `🏗️build/🧭️invocation/🧪️tests/🛰️plan/🟦️.ts` | g1-m11 | “error: A test reached the live repository store of the checkout /Users/ueli/.l/3f08/s/repo-3; give it a private repository workspace (privateRepositor…” | `🏗️build/🧭️invocation (module dir)` | none |
| `🏗️build/🧹️cache-gc/🧪️tests/🛡️tool-pins/🟦️.ts` | g1-m11 | “TypeError: undefined is not an object (evaluating 'ports.missingBefore.length')” | `🏗️build/🧹️cache-gc (module dir)` | none |
| `🧪️tests/🧭️callers/🟦️.ts` | g1-m15 | “error: expect(received).toBe(expected) \| Expected: true \| Received: false” | `🏃️process/🔒️leases/📁️physical (module dir)` | none |
| `⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc/🎯️selected/🧪️tests/🟦️.ts` | g1-m21 | “TypeError: {} is not iterable” | `⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc/🎯️selected (module dir)` | none |
| `🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🧪️tests/🟦️.ts` (also worthless TSV verdict on g1-m02) | g1-m21 | “RepoError: invalid build.remote-execution.declared-remote-operation-text-required {"key":"fault.required-argument"}” | `🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation (module dir)` | none |
| `🏗️build/🧭️invocation/🏃️run/🧪️tests/recording-admission.test.ts` | g1-m21 | “error: A test reached the live repository store of the checkout /Users/ueli/.l/3f08/s/repo-4; give it a private repository workspace (privateRepositor…” | `🏗️build/🧭️invocation/🏃️run (module dir)` | none |

## (4) Unknown — 102 files

| test file | worker | first error | suspected module | stage that may already fix it |
|---|---|---|---|---|
| `⚡️caching/🦀️cargo/🗃️unit-cache/💾️store/🧪️tests/♻️restore-idempotent/🟦️.ts` | g1-m02 | “error: a unit restored twice keeps the inode of its output and its hard link” | `⚡️caching/🦀️cargo/🗃️unit-cache/💾️store (module dir)` | none |
| `⚡️caching/🦀️cargo/🗃️unit-cache/💾️store/🧪️tests/🗺️roots/🟦️.ts` | g1-m02 | “error: expect(received).toBeDefined() \| Received: undefined” | `⚡️caching/🦀️cargo/🗃️unit-cache/💾️store (module dir)` | test file in common-batch-5a, common-batch-5a-stage |
| `⚡️caching/🦀️cargo/🗃️unit-cache/🛰️fleet/📤️uploader/🔒️ownership/🧪️tests/🟦️.test.ts` | g1-m02 | “error: Private workspace required” | `⚡️caching/🦀️cargo/🗃️unit-cache/🛰️fleet/📤️uploader/🔒️ownership (module dir)` | none |
| `⚡️caching/🦀️cargo/🗃️unit-cache/🛰️fleet/🧪️tests/🌳️rooted/🟦️cancel.test.ts` | g1-m02 | “error: store” | `⚡️caching/🦀️cargo/🗃️unit-cache/🛰️fleet (module dir)` | none |
| `⚡️caching/🦀️cargo/🗃️unit-cache/🧪️tests/⌛️headroom-first/growth-needed.test.ts` | g1-m02 | “error: growth” | `⚡️caching/🦀️cargo/🗃️unit-cache (module dir)` | module dir in common-batch-5a, common-batch-5a-stage |
| `⚡️caching/🦀️cargo/🗃️unit-cache/🧪️tests/🌱️incremental/🟦️.ts` | g1-m02 | “error: expect(received).toBe(expected) \| Expected: true \| Received: false” | `⚡️caching/🦀️cargo/🗃️unit-cache (module dir)` | module dir in common-batch-5a, common-batch-5a-stage |
| `⚡️caching/🦀️cargo/🗃️unit-cache/🧪️tests/🧠️preflight/🟦️.ts` | g1-m02 | “error: Traceback (most recent call last):” | `⚡️caching/🦀️cargo/🗃️unit-cache (module dir)` | module dir in common-batch-5a, common-batch-5a-stage |
| `⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/📍️placement/🧪️tests/🟦️.ts` | g1-m02 | “error: capacity: below the smallest birth” | `⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/📍️placement (module dir)` | none |
| `⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/🧩️image/🧪️tests/birth-reclaim.test.ts` | g1-m02 | “error: expect(received).toBe(expected) \| Expected: "birth" \| Received: "refused"” | `⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/🧩️image (module dir)` | none |
| `⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/🧩️image/🧪️tests/🟦️.ts` | g1-m02 | “error: expect(received).toEqual(expected)” | `⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/🧩️image (module dir)` | none |
| `⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/🧪️tests/⏳️birth-wait/🟦️.ts` | g1-m02 | “error: expect(received).toBe(expected) \| Expected: "waiting" \| Received: "acquired"” | `⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool (module dir)` | none |
| `⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/📤️retention/🧪️tests/🔐️retention-io/🟦️.ts` | g1-m02 | “error: expect(received).toBeGreaterThan(expected) \| Expected: > 54372 \| Received: -1” | `⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/📤️retention (module dir)` | none |
| `🏗️build/⌨️command/📥️context/🧪️tests/🟦️.ts` | g1-m02 | “error: expect(received).toEqual(expected)” | `🏗️build/⌨️command/📥️context (module dir)` | none |
| `🏗️build/⌨️command/📦️dependencies/🧪️tests/🐍️python-sync/🐍️routing.test.ts` | g1-m02 | “error: expect(received).toBeGreaterThan(expected) \| Expected: > -1 \| Received: -1” | `🏗️build/⌨️command/📦️dependencies (module dir)` | none |
| `🏗️build/🌡️host-capacity/🧪️tests/🌊️blocking-stdio/🟦️.ts` | g1-m02 | “error: expect(received).toContain(expected) \| Expected to contain: "background process" \| Received: ""” | `🏗️build/🌡️host-capacity (module dir)` | none |
| `🏗️build/🌡️host-capacity/🧪️tests/🌤️followup/🟦️.ts` | g1-m02 | “error: its own last run, a week ago, executed nothing” | `🏗️build/🌡️host-capacity (module dir)` | none |
| `🏗️build/🌡️host-capacity/🧪️tests/🛟️unsatisfiable/🟦️.ts` | g1-m02 | “error: expect(received).toBe(expected) \| Expected: 3612 \| Received: 1360” | `🏗️build/🌡️host-capacity (module dir)` | none |
| `🏗️build/🌡️host-capacity/🧪️tests/🧮️arguments/🟦️.ts` | g1-m02 | “error: {"args":["graph"],"environment":{"SEMIO_BUILD_PARALLEL":"2"}}” | `🏗️build/🌡️host-capacity (module dir)` | none |
| `🏗️build/🌡️host-capacity/🧪️tests/🪨️lane-store-closure/🟦️.ts` | g1-m02 | “error: expect(received).toEqual(expected)” | `🏗️build/🌡️host-capacity (module dir)` | none |
| `🏗️build/🌡️host-capacity/🧹️disk-recovery/🧱️native-shards/🧪️tests/🟦️.ts` | g1-m02 | “error: Exact funded Nx native sibling required” | `🏗️build/🌡️host-capacity/🧹️disk-recovery/🧱️native-shards (module dir)` | none |
| `🏗️build/🌡️host-capacity/🧹️disk-watermark/🧪️tests/🚨️handoff.test.ts` | g1-m02 | “error: expect(received).toEqual(expected)” | `🏗️build/🌡️host-capacity/🧹️disk-watermark (module dir)` | none |
| `🏗️build/🏛️sealed/🚦️trampoline/🛟️fallback/🧪️tests/🟦️.ts` | g1-m02 | “error: expect(received).toBe(expected) \| Expected: 9 \| Received: 75” | `🏗️build/🏛️sealed/🚦️trampoline/🛟️fallback (module dir)` | none |
| `🏗️build/🏛️sealed/🚦️trampoline/🧪️tests/refresh-idle.test.ts` | g1-m02 | “error: repo service host stop” | `🏗️build/🏛️sealed/🚦️trampoline (module dir)` | none |
| `🏗️build/🏛️sealed/🚦️trampoline/🧪️tests/scheduler-controls.test.ts` | g1-m02 | “error: repo service host stop” | `🏗️build/🏛️sealed/🚦️trampoline (module dir)` | none |
| `🏗️build/🏛️sealed/🧪️tests/✅️verified-capture/🟦️.ts` | g1-m02 | “error: a command that began before the capture of the stored snapshot takes it” | `🏗️build/🏛️sealed (module dir)` | none |
| `🏗️build/🏛️sealed/🧪️tests/📏️closure/🟦️.ts` | g1-m02 | “error: expect(received).toEqual(expected)” | `🏗️build/🏛️sealed (module dir)` | none |
| `🏗️build/🏛️sealed/🧪️tests/🔭️named-exports/🟦️.ts` | g1-m02 | “error: the captured workspace package uses its owned source row” | `🏗️build/🏛️sealed (module dir)` | none |
| `🏗️build/🔬️test-file/🎯️affected/🧪️tests/🟦️.ts` | g1-m02 | “error: expect(received).toBe(expected) \| Expected: 0 \| Received: 2” | `🏗️build/🔬️test-file/🎯️affected (module dir)` | none |
| `🏗️build/🔬️test-file/🧪️tests/🗂️overlay-policy/🟦️.ts` | g1-m02 | “error: [test-file] x/new.test.ts is not verified: no machine has condition overlay-gap” | `🏗️build/🔬️test-file (module dir)` | module dir in silent-test, silent-test-stage |
| `🏗️build/🔬️test-file/🧪️vitest/🧠️selection-cache/🧪️tests/🟦️.ts` | g1-m02 | “error: expect(received).toContain(expected) \| Expected to contain: "undefined" \| Received: [ "35711", "object" ]” | `🏗️build/🔬️test-file (module dir)` | module dir in silent-test, silent-test-stage |
| `🏗️build/🗄️cas/📋️status/🧪️tests/🟦️.ts` | g1-m02 | “error: expect(received).toEqual(expected) \| Expected: 17179869184 \| Received: 55834574848” | `🏗️build/🗄️cas/📋️status (module dir)` | none |
| `🏗️build/🗄️cas/📌️pins/🧪️tests/🚧️bounded/🟦️.ts` | g1-m02 | “error: newest shed first” | `🏗️build/🗄️cas/📌️pins (module dir)` | none |
| `🏗️build/🗄️cas/📒️ledger/🧪️tests/🤫️idle-compact.test.ts` | g1-m02 | “error: expect(received).toBe(expected) \| Expected: 1000000 \| Received: 1798176641180.9646” | `🏗️build/🗄️cas/📒️ledger (module dir)` | none |
| `🏗️build/🚉️land/🎭️stage-run/🦀️cargo/🧪️tests/🟦️.ts` | g1-m02 | “error: The case-sensitive compiler partition is unavailable on this host; this Cargo session runs on the plain machine-state store of any other platfo…” | `🏗️build/🚉️land/🎭️stage-run/🦀️cargo (module dir)` | none |
| `🏗️build/🚪️door/🧪️tests/📤️output/🟦️.ts` | g1-m02 | “error: the fake governor forced a wait” | `🏗️build/🚪️door (module dir)` | none |
| `🏗️build/🚪️door/🧪️tests/🚦️startup/🟦️.ts` | g1-m02 | “error: help modules” | `🏗️build/🚪️door (module dir)` | none |
| `🏗️build/🧭️invocation/🗓️schedule/🧪️tests/🎫️grant/🟦️.test.ts` | g1-m02 | “error: grant inside” | `🏗️build/🧭️invocation/🗓️schedule (module dir)` | none |
| `⚡️caching/🦀️cargo/🗃️unit-cache/🧪️tests/📸️snapshot-roots/🟦️.ts` | g1-m07 | “error: expect(received).toBe(expected) \| Expected: "287b9ef87dce6583539ff17ae3fdecbd79ca210120ca7912cd007931ee6e9b8c" \| Received: "b4ce0aa23ce77f596…” | `⚡️caching/🦀️cargo/🗃️unit-cache (module dir)` | test file in common-batch-5a, common-batch-5a-stage; module dir in common-batch-5a, common-batch-5a-stage |
| `⚡️caching/🦀️cargo/🗃️unit-cache/🧪️tests/🪢️wedge/🟦️.ts` | g1-m07 | “error: expect(received).toBe(expected) \| Expected: true \| Received: false” | `⚡️caching/🦀️cargo/🗃️unit-cache (module dir)` | test file in common-batch-5a, common-batch-5a-stage; module dir in common-batch-5a, common-batch-5a-stage |
| `🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🧪️tests/dedicated-policy.test.ts` (also worthless TSV verdict on g1-m11) | g1-m07 | “error: expect(received).toEqual(expected)” | `🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation (module dir)` | none |
| `🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🧾️process-matrix/🧪️tests/🟦️.test.ts` (also worthless TSV verdict on g1-m02) | g1-m07 | “error: expect(received).toBe(expected) \| Expected: false \| Received: true” | `🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🧾️process-matrix (module dir)` | none |
| `🏗️build/🌐️remote-execution/🚀️offload/🧪️tests/🎯️determinism/🟦️.ts` (also worthless TSV verdict on g1-m02) | g1-m07 | “error: proc-macro libt-def456.dylib: worker against local (464192 against 423104 bytes)” | `🏗️build/🌐️remote-execution/🚀️offload (module dir)` | test file in common-batch-5a, common-batch-5a-stage |
| `🏗️build/🌐️remote-execution/🚀️offload/🧪️tests/🟦️.ts` (also worthless TSV verdict on g1-m02) | g1-m07 | “error: expect(received).toEqual(expected)” | `🏗️build/🌐️remote-execution/🚀️offload (module dir)` | test file in common-batch-5a, common-batch-5a-stage |
| `🏗️build/🌐️remote-execution/🚀️offload/🧪️tests/🤝️eligible/🟦️.ts` (also worthless TSV verdict on g1-m02) | g1-m07 | “error: expect(received).toContain(expected) \| Expected to contain: "full" \| Received: "Content store answered 507 for cas/x: Insufficient storage"” | `🏗️build/🌐️remote-execution/🚀️offload (module dir)` | none |
| `🏗️build/🌐️remote-execution/🚀️offload/🧪️tests/🧷️memo-root/🟦️.ts` (also worthless TSV verdict on g1-m11) | g1-m07 | “error: the checkout root marked by its git directory” | `🏗️build/🌐️remote-execution/🚀️offload (module dir)` | test file in common-batch-5b, common-batch-5b-stage |
| `🏗️build/🌐️remote-execution/🛰️sidecar/👷️agent/🎭️roles/🧪️tests/🟦️.ts` (also worthless TSV verdict on g1-m11) | g1-m07 | “output cut (no error line in output)” | `🏗️build/🌐️remote-execution/🛰️sidecar/👷️agent/🎭️roles (module dir)` | none |
| `🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/📦️dependency-capacity/🧪️tests/🟦️.ts` (also worthless TSV verdict on g1-m11) | g1-m07 | “error: expect(received).toEqual(expected) \| Expected: 1 \| Received: 4” | `🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/📦️dependency-capacity (module dir)` | none |
| `🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🧪️tests/🔄️refresh/🟦️.ts` (also worthless TSV verdict on g1-m11) | g1-m07 | “error: expect(received).toBe(expected) \| Expected: "silent" \| Received: "ready"” | `🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready (module dir)` | none |
| `🏗️build/🌡️host-capacity/🧪️tests/🔼️upgrade/zz-dbg.test.ts` | g1-m07 | “error: expect(received).toBe(expected) \| Expected: true \| Received: false” | `🏗️build/🌡️host-capacity (module dir)` | none |
| `🏗️build/🌡️host-capacity/🧪️tests/🚦️native-cargo-grant/🟦️.ts` | g1-m07 | “error: eight asked on 8000 MB available run with two” | `🏗️build/🌡️host-capacity (module dir)` | none |
| `🏗️build/🌡️host-capacity/🧪️tests/🦀️cargo-scaling/🟦️.ts` | g1-m07 | “error: expect(received).toBe(expected) \| Expected: true \| Received: false” | `🏗️build/🌡️host-capacity (module dir)` | none |
| `🏗️build/🌡️host-capacity/🧪️tests/🪆️nested/🟦️.ts` | g1-m07 | “error: expect(received).rejects.toThrow(expected) \| Expected promise that rejects \| Received promise that resolved: Promise { <resolved> }” | `🏗️build/🌡️host-capacity (module dir)` | none |
| `🏗️build/🌡️host-capacity/🧹️disk-recovery/🖼️image-slack/🧪️tests/♻️reclaim/🟦️.ts` | g1-m07 | “error: expect(received).toEqual(expected)” | `🏗️build/🌡️host-capacity/🧹️disk-recovery/🖼️image-slack (module dir)` | none |
| `🏗️build/🚀️bootstrap/⌨️cli/🧪️tests/🟦️-orig06.ts` | g1-m07 | “error: build” | `🏗️build/🚀️bootstrap/⌨️cli (module dir)` | none |
| `🏗️build/🧭️invocation/🕸️graph/🧠️memo/🧮️derive/♨️warm/🧪️tests/🟦️.ts` | g1-m07 | “error: expect(received).toThrow(expected) \| Expected substring: "already serves" \| Received message: "failed build.invocation.a-warm-deriver-already…” | `🏗️build/🧭️invocation/🕸️graph/🧠️memo/🧮️derive/♨️warm (module dir)` | none |
| `🏗️build/🧭️invocation/🕸️graph/🧪️tests/🫧️overlay/🟦️.ts` | g1-m07 | “error: expect(received).toThrow(expected) \| Expected substring: "Fresh selected overlay invocation required" \| Received message: "ENOENT: no such fi…” | `🏗️build/🧭️invocation/🕸️graph (module dir)` | none |
| `🏗️build/🧹️cache-gc/🧪️tests/pressure-adoption.test.ts` | g1-m07 | “error: one-byte-short” | `🏗️build/🧹️cache-gc (module dir)` | none |
| `⚡️caching/🦀️cargo/🗃️unit-cache/🎰️jobserver/🧪️tests/🚦️pool/🟦️.ts` | g1-m11 | “error: shimmed on a miss, -j4” | `⚡️caching/🦀️cargo/🗃️unit-cache/🎰️jobserver (module dir)` | none |
| `⚡️caching/🦀️cargo/🗃️unit-cache/🛰️fleet/📤️uploader/🧪️tests/🟦️.ts` | g1-m11 | “error: expect(received).toEqual(expected)” | `⚡️caching/🦀️cargo/🗃️unit-cache/🛰️fleet/📤️uploader (module dir)` | test file in common-batch-5a, common-batch-5a-stage; module dir in common-batch-5a, common-batch-5a-stage |
| `⚡️caching/🦀️cargo/🗃️unit-cache/🛰️fleet/📤️uploader/🧪️tests/🟦️cancel-offer.test.ts` | g1-m11 | “error: expect(received).toBe(expected) \| Expected: true \| Received: false” | `⚡️caching/🦀️cargo/🗃️unit-cache/🛰️fleet/📤️uploader (module dir)` | module dir in common-batch-5a, common-batch-5a-stage |
| `⚡️caching/🦀️cargo/🗃️unit-cache/🧪️tests/🔭️cutoff/🟦️.ts` | g1-m11 | “error: a is compiled, b and c are served” | `⚡️caching/🦀️cargo/🗃️unit-cache (module dir)` | module dir in common-batch-5a, common-batch-5a-stage |
| `⚡️caching/🦀️cargo/🗃️unit-cache/🧪️tests/🟦️.ts` | g1-m11 | “error: expect(received).toBeGreaterThan(expected) \| Expected: > 0 \| Received: 0” | `⚡️caching/🦀️cargo/🗃️unit-cache (module dir)` | test file in common-batch-5a, common-batch-5a-stage; module dir in common-batch-5a, common-batch-5a-stage |
| `⚡️caching/🦀️cargo/🗃️unit-cache/🩺️stage/🧪️tests/🟦️.ts` | g1-m11 | “error: expect(received).toBe(expected) \| Expected: 0 \| Received: 42” | `⚡️caching/🦀️cargo/🗃️unit-cache/🩺️stage (module dir)` | none |
| `🏗️build/⌨️command/🧪️tests/🟦️.ts` | g1-m11 | “error: /🕸️graph/📥️load/🟦️.ts” | `🏗️build/⌨️command (module dir)` | none |
| `🏗️build/🌡️host-capacity/🔍️cargo-inspection/🧪️tests/🟦️.ts` | g1-m11 | “error: root-without-expected-digest” | `🏗️build/🌡️host-capacity/🔍️cargo-inspection (module dir)` | none |
| `🏗️build/🌡️host-capacity/🧪️tests/👥️agents/🟦️.ts` | g1-m11 | “error: expect(received).toEqual(expected)” | `🏗️build/🌡️host-capacity (module dir)` | none |
| `🏗️build/🌡️host-capacity/🧪️tests/📉️shrink/🟦️.ts` | g1-m11 | “error: {"total":16384,"available":7830,"fixed":6627,"minimum":2048,"waited":0}” | `🏗️build/🌡️host-capacity (module dir)` | none |
| `🏗️build/🌡️host-capacity/🧪️tests/🔼️upgrade/zz-de.test.ts` | g1-m11 | “error: expect(received).toBe(expected) \| Expected: true \| Received: false” | `🏗️build/🌡️host-capacity (module dir)` | none |
| `🏗️build/🌡️host-capacity/🧪️tests/🔼️upgrade/🟦️.ts` | g1-m11 | “error: expect(received).toBe(expected) \| Expected: true \| Received: false” | `🏗️build/🌡️host-capacity (module dir)` | none |
| `🏗️build/🏛️sealed/🧪️tests/🧺️shared-generation/🟦️.ts` | g1-m11 | “error: expect(received).toBe(expected) \| Expected: 1 \| Received: 0” | `🏗️build/🏛️sealed (module dir)` | none |
| `🏗️build/🏛️sealed/🪪️pin-scope/🧪️tests/🟦️.ts` | g1-m11 | “error: ambient pin without owner” | `🏗️build/🏛️sealed/🪪️pin-scope (module dir)` | none |
| `🏗️build/🏥️compile-health/🧪️tests/🎫️tickets/🟦️.ts` | g1-m11 | “error: expect(received).toBe(expected) \| Expected: "Unknown family bench; known: tests, wasm" \| Received: "Usage: repo fleet schedule [--once\|--wat…” | `🏗️build/🏥️compile-health (module dir)` | module dir in common-batch-5a, common-batch-5a-stage |
| `🏗️build/🔬️test-file/🌐️remote/⏳️grace/🧪️tests/🟦️.test.ts` | g1-m11 | “error: expect(received).toBe(expected) \| Expected: 10000 \| Received: 25000” | `🏗️build/🔬️test-file/🌐️remote/⏳️grace (module dir)` | none |
| `🏗️build/🔬️test-file/🧪️tests/🌐️remote/🟦️.ts` | g1-m11 | “error: local-optional-skip” | `🏗️build/🔬️test-file (module dir)` | module dir in silent-test, silent-test-stage |
| `🏗️build/🧭️invocation/🧪️tests/📏️service-restart-law/🟦️.ts` | g1-m11 | “error: agent” | `🏗️build/🧭️invocation (module dir)` | none |
| `🏗️build/🧭️invocation/🧪️tests/🔗️process-chain/🟦️.ts` | g1-m11 | “error: expect(received).toThrow(expected) \| Expected substring: "build.closure.adopted-publication-bounded" \| Received message: "invalid build.closu…” | `🏗️build/🧭️invocation (module dir)` | none |
| `🏗️build/🧹️cache-gc/🧪️tests/🟦️.ts` | g1-m11 | “error: expect(received).toBe(expected) \| Expected: true \| Received: false” | `🏗️build/🧹️cache-gc (module dir)` | none |
| `🏗️build/🧹️cache-gc/🪣️stage-sweep/🧪️tests/🟦️.ts` | g1-m11 | “error: expect(received).toEqual(expected)” | `🏗️build/🧹️cache-gc/🪣️stage-sweep (module dir)` | none |
| `🏗️build/🧺️fleet-collect/🏗️build-outputs/🧪️tests/🟦️.ts` | g1-m11 | “error: expect(received).toBeUndefined() \| Received: "/classes must contain at most 12 item(s)"” | `🏗️build/🧺️fleet-collect/🏗️build-outputs (module dir)` | none |
| `⚡️caching/💾️storage/🧾️ledger/🧪️tests/🔮️sqlite/🟦️.ts` | g1-m15 | “error: expect(received).toEqual(expected)” | `⚡️caching/💾️storage/🧾️ledger (module dir)` | none |
| `🏗️build/🌐️remote-execution/🚀️offload/🔬️checkout-test/🧪️tests/🎯️target-platform/🟦️.ts` (also worthless TSV verdict on g1-m02) | g1-m15 | “error: expect(received).toHaveLength(expected) \| Expected length: 2 \| Received length: 1” | `🏗️build/🌐️remote-execution/🚀️offload/🔬️checkout-test (module dir)` | test file in common-batch-5a, common-batch-5a-stage |
| `🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/⌨️command/🧪️tests/placement-budget.test.ts` (also worthless TSV verdict on g1-m11) | g1-m15 | “error: catalogue default exceeds the worker room” | `🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/⌨️command (module dir)` | none |
| `🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🧪️tests/refusal-details.test.ts` (also worthless TSV verdict on g1-m02) | g1-m15 | “error: expect(received).toBe(expected) \| Expected: 1 \| Received: 2” | `🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation (module dir)` | none |
| `🏗️build/🌐️remote-execution/🚀️offload/🧪️tests/🔐️write-denied/🟦️.ts` (also worthless TSV verdict on g1-m02) | g1-m15 | “error: expect(received).toBe(expected) \| Expected: 0 \| Received: 8” | `🏗️build/🌐️remote-execution/🚀️offload (module dir)` | none |
| `🏗️build/🌡️host-capacity/🧪️tests/🟦️.ts` | g1-m15 | “error: tools setup is a command block” | `🏗️build/🌡️host-capacity (module dir)` | none |
| `⚡️caching/🦀️cargo/🗃️unit-cache/💾️store/🧪️tests/🕰️restored-mtime/🟦️.test.ts` | g1-m21 | “error: expect(received).toBe(expected) \| Expected: "true" \| Received: undefined” | `⚡️caching/🦀️cargo/🗃️unit-cache/💾️store (module dir)` | none |
| `⚡️caching/🦀️cargo/🗃️unit-cache/🧪️tests/🆔️metadata/🟦️.ts` | g1-m21 | “error: a is compiled again, b is served” | `⚡️caching/🦀️cargo/🗃️unit-cache (module dir)` | module dir in common-batch-5a, common-batch-5a-stage |
| `⚡️caching/🦀️cargo/🗃️unit-cache/🧪️tests/🕵️leaks/🟦️.ts` | g1-m21 | “error: expect(received).toMatchObject(expected)” | `⚡️caching/🦀️cargo/🗃️unit-cache (module dir)` | test file in common-batch-5a, common-batch-5a-stage; module dir in common-batch-5a, common-batch-5a-stage |
| `⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc/🪢️supersession/🧪️tests/🟦️.ts` | g1-m21 | “error: expect(received).toBe(expected) \| Expected: "28443aeace889b3e9bc4411f134e860309beea04d7202417db03953fffcec3cf" \| Received: undefined” | `⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc/🪢️supersession (module dir)` | none |
| `🏗️build/⚙️operations/🔤️options/🧪️tests/🟦️.ts` | g1-m21 | “error: expect(received).toEqual(expected)” | `🏗️build/⚙️operations/🔤️options (module dir)` | none |
| `🏗️build/🌐️remote-execution/⌨️command/🧪️tests/🟦️.ts` | g1-m21 | “error: unused message status.progress” | `🏗️build/🌐️remote-execution/⌨️command (module dir)` | none |
| `🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🧪️tests/🧷️failure-log/🟦️.ts` | g1-m21 | “error: one timing row for the ended stage” | `🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready (module dir)` | none |
| `🏗️build/🌡️host-capacity/🧪️tests/host-policy.test.ts` | g1-m21 | “error: expect(received).toThrow(expected) \| Expected substring: "/attaches" \| Received function did not throw” | `🏗️build/🌡️host-capacity (module dir)` | none |
| `🏗️build/🏛️sealed/🚦️trampoline/🧪️tests/host-start-refresh.test.ts` | g1-m21 | “error: expect(received).toBe(expected) \| Expected: false \| Received: true” | `🏗️build/🏛️sealed/🚦️trampoline (module dir)` | none |
| `🏗️build/🚉️land/🏷️checkout/🧪️tests/🟦️.ts` | g1-m21 | “error: expect(received).toBe(expected) \| Expected: false \| Received: true” | `🏗️build/🚉️land/🏷️checkout (module dir)` | none |
| `🏗️build/🚉️land/🧪️tests/🪟️cache-alias/🟦️.test.ts` | g1-m21 | “error: external” | `🏗️build/🚉️land (module dir)` | module dir in common-batch-5b, common-batch-5b-stage |
| `🏗️build/🚢️fleet-status/🧪️tests/🟦️.ts` | g1-m21 | “error: seed101-78” | `🏗️build/🚢️fleet-status (module dir)` | test file in common-batch-5a, common-batch-5a-stage; module dir in common-batch-5b, common-batch-5b-stage |
| `🏗️build/🚧️limits/🧪️tests/🧭️module-paths/🟦️.ts` | g1-m21 | “error: a path dependency the lock does not know” | `🏗️build/🚧️limits (module dir)` | none |
| `🏗️build/🚪️door/🧯️dependency-heal/🧪️tests/🟦️.ts` | g1-m21 | “error: expect(received).toBe(expected) \| Expected: "existing" \| Received: "/Users/ueli/.l/3f08/s/repo-4/.cache/scratch/61365-process-N2laqM/heal-5JF…” | `🏗️build/🚪️door/🧯️dependency-heal (module dir)` | none |
| `🏗️build/🦀️rust-change/🧪️tests/🧭️ownership/🟦️.ts` | g1-m21 | “error: expect(received).toEqual(expected)” | `🏗️build/🦀️rust-change (module dir)` | none |
| `🏗️build/🧭️invocation/🗓️schedule/🦀️source/🧪️tests/🟦️.ts` | g1-m21 | “error: expect(received).toEqual(expected)” | `🏗️build/🧭️invocation/🗓️schedule/🦀️source (module dir)` | none |
| `🏗️build/🧭️invocation/🧪️tests/📌️per-target-plan/🟦️.ts` | g1-m21 | “error: expect(received).not.toBe(expected) \| Expected: not "hung"” | `🏗️build/🧭️invocation (module dir)` | none |

## No evidence — no failing test in the output, verdict is `failed` — 32 files

Output has no `(fail)` line: the file crashed or was cut before a test failed. Listed separately, not triaged.

| test file | worker | first error | note |
|---|---|---|---|
| `🏗️build/🚀️bootstrap/⌨️cli/🧪️tests/🦀️dependency-recovery/🟦️.ts` | g1-m02 | “error: Cannot find module './🐍️python.json' from '/Users/ueli/.l/3f08/s/repo/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚀️bootstrap/⌨️c…” |  |
| `⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/🆘️host-free/🧪️tests/🟦️.ts` | g1-m07 | “SyntaxError: Export named 'laneImageHostKeepBytesV1' not found in module '/Users/ueli/.l/3f08/s/repo/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library…” | exported name missing in the module (see note 2) |
| `⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/📍️placement/🧪️tests/birth-reclaim.test.ts` (also worthless TSV verdict on g1-m02) | g1-m07 | “SyntaxError: Export named 'laneBirthRequirementV1' not found in module '/Users/ueli/.l/3f08/s/repo/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡…” | exported name missing in the module (see note 2) |
| `⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/🧪️tests/💾️disk-admission/🟦️.ts` | g1-m07 | “SyntaxError: Export named 'laneDemandBytesV1' not found in module '/Users/ueli/.l/3f08/s/repo/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️cach…” | exported name missing in the module (see note 2) |
| `⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/🧪️tests/🧮️fit/🟦️.ts` | g1-m07 | “SyntaxError: Export named 'laneLearnedBytesV1' not found in module '/Users/ueli/.l/3f08/s/repo/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️cac…” | exported name missing in the module (see note 2) |
| `⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🧪️tests/owns-image.test.ts` (also worthless TSV verdict on g1-m02) | g1-m07 | “SyntaxError: Export named 'laneOwnsImageV1' not found in module '/Users/ueli/.l/3f08/s/repo/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️cachin…” | exported name missing in the module (see note 2) |
| `⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc/📏️tree/🧪️tests/🔁️resilient-removal/🟦️.ts` (also worthless TSV verdict on g1-m11) | g1-m07 | “SyntaxError: Export named 'removeTreeResilientV1' not found in module '/Users/ueli/.l/3f08/s/repo/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️…” | exported name missing in the module (see note 2) |
| `🏗️build/🌡️host-capacity/💽️disk/🧪️tests/🛟️sparse-discount/🟦️.ts` | g1-m07 | “SyntaxError: Export named 'discountSparseGrowthV1' not found in module '/Users/ueli/.l/3f08/s/repo/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗…” | exported name missing in the module (see note 2) |
| `🏗️build/🌡️host-capacity/🧪️tests/🛰️planned-grant/🥒️.feature` | g1-m07 | “error: Native creator requires its exact initial directory state” |  |
| `🏗️build/🌡️host-capacity/🧹️disk-watermark/🧪️tests/🛟️floor/🟦️.ts` | g1-m07 | “SyntaxError: Export named 'diskFloorSparseImagesV1' not found in module '/Users/ueli/.l/3f08/s/repo/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/…” | exported name missing in the module (see note 2) |
| `🏗️build/🚀️bootstrap/⌨️cli/🧪️tests/💽️image-recovery/grow.test.ts` | g1-m07 | “SyntaxError: Export named 'admitsNativeImageDiskRecoveryV1' not found in module '/Users/ueli/.l/3f08/s/repo/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️…” | exported name missing in the module (see note 2) |
| `🏗️build/🧹️cache-gc/🧪️tests/rust-scope.test.ts` | g1-m07 | “SyntaxError: Export named 'cacheSelectedImagesV1' not found in module '/Users/ueli/.l/3f08/s/repo/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️…” | exported name missing in the module (see note 2) |
| `🏗️build/🧺️fleet-collect/🧪️tests/🔄️stale-daemon.test.ts` | g1-m07 | “SyntaxError: Export named 'staleDaemonDecisionV1' not found in module '/Users/ueli/.l/3f08/s/repo/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️…” | exported name missing in the module (see note 2) |
| `🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🧪️tests/🧮️stage-need/warden-demand.test.ts` | g1-m11 | “output cut” | output cut |
| `🏗️build/🌐️remote-execution/🚀️offload/🪪️profile/🧪️tests/🟦️.ts` (also worthless TSV verdict on g1-m11) | g1-m18 | “output cut” | output cut |
| `🏗️build/🌐️remote-execution/🚢️status/🧪️tests/🟦️.ts` (also worthless TSV verdict on g1-m02) | g1-m18 | “output cut” | output cut |
| `🏗️build/🌐️remote-execution/🛰️agent/💽️disk/🧪️tests/🪟️volume/🟦️.ts` (also worthless TSV verdict on g1-m02) | g1-m18 | “output cut” | output cut |
| `🏗️build/🌐️remote-execution/🛰️agent/🩹️launcher-refusal/🧪️tests/🔌️worker/🟦️.ts` (also worthless TSV verdict on g1-m11) | g1-m18 | “output cut” | output cut |
| `🏗️build/🌐️remote-execution/🛰️agent/🩹️launcher-refusal/🧪️tests/🟦️.ts` (also worthless TSV verdict on g1-m11) | g1-m18 | “output cut” | output cut |
| `🏗️build/🌐️remote-execution/🛰️agent/🩺️compiler/🧪️tests/🟦️.ts` (also worthless TSV verdict on g1-m02) | g1-m18 | “output cut” | output cut |
| `🏗️build/🌐️remote-execution/🛰️sidecar/⏸️release-yield/🧪️tests/🏗️worker-executing/🟦️.ts` (also worthless TSV verdict on g1-m02) | g1-m18 | “output cut” | output cut |
| `🏗️build/🌐️remote-execution/🛰️sidecar/📉️file-events/🧪️tests/🟦️.ts` (also worthless TSV verdict on g1-m02) | g1-m18 | “output cut” | output cut |
| `🏗️build/🌐️remote-execution/🛰️sidecar/🕸️graph/📥️adoption/🧪️tests/🟦️.ts` (also worthless TSV verdict on g1-m02) | g1-m18 | “output cut” | output cut |
| `🏗️build/🌐️remote-execution/🛰️sidecar/🕸️graph/🤲️reader/🧪️tests/lease-admission.test.ts` (also worthless TSV verdict on g1-m11) | g1-m18 | “output cut” | output cut |
| `🏗️build/🌐️remote-execution/🛰️sidecar/🗄️cache/🧒️maintenance/🧪️tests/🟦️.ts` (also worthless TSV verdict on g1-m11) | g1-m18 | “output cut” | output cut |
| `🏗️build/🌐️remote-execution/🛰️sidecar/🗄️cache/🧷️products-image/🧪️tests/🟦️.ts` (also worthless TSV verdict on g1-m11) | g1-m18 | “output cut” | output cut |
| `🏗️build/🌡️host-capacity/🛰️resident-servers/🧪️tests/🎻️orchestrator/🟦️.ts` | g1-m21 | “SyntaxError: Export named 'withOrchestratorCapacityV1' not found in module '/Users/ueli/.l/3f08/s/repo-5/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️lib…” | exported name missing in the module (see note 2) |
| `🏗️build/🏛️sealed/🔁️promoter/🎟️capacity/🧪️tests/current-admission.test.ts` | g1-m21 | “SyntaxError: Export named 'publicationPhasedV1' not found in module '/Users/ueli/.l/3f08/s/repo-4/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️…” | exported name missing in the module (see note 2) |
| `🏗️build/🏛️sealed/🧪️tests/🚦️trampoline/🟦️.ts` | g1-m21 | “output cut” | output cut |
| `🏗️build/🗄️cas/🧪️tests/🏝️allocated/🟦️.ts` | g1-m21 | “SyntaxError: Export named 'casOwnedVolumePartitionV1' not found in module '/Users/ueli/.l/3f08/s/repo-4/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️libr…” | exported name missing in the module (see note 2) |
| `🏗️build/🗄️cas/🧪️tests/🧊️owned-volume/🟦️.ts` | g1-m21 | “SyntaxError: Export named 'casOwnedVolumePartitionV1' not found in module '/Users/ueli/.l/3f08/s/repo-4/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️libr…” | exported name missing in the module (see note 2) |
| `🏗️build/🗄️cas/🧪️tests/🪢️host-bound-cap/🟦️.test.ts` | g1-m21 | “SyntaxError: Export named 'casHostBoundV1' not found in module '/Users/ueli/.l/3f08/s/repo-4/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build…” | exported name missing in the module (see note 2) |

## Notes

1. **Group 3 “live repository store”** (4 files): the test writes into a live repo store. Fix is isolation (private workspace in the test), a test defect.
2. **Missing exports (no evidence list).** 16 files crash on load with `SyntaxError: Export named '…V1' not found`. Checked in the local source: e.g. `laneOwnsImageV1` is imported by `lane/🧪️tests/owns-image.test.ts` but `lane/🟦️.ts` has no such export. The same name is absent from all three stages. It is a real defect (test imports a symbol the module lost) unless a worker snapshot is stale; the local source says it is missing too.
3. **Group 2** is the explicit long-duration failures plus wait/load messages. A rerun with an idle worker is the test to tell them apart.
5. **The 12 `g1-m18` no-evidence files** have a batch `.out` of kind `fault` / `unavailable`: “no compatible worker can accept this action … g1-m18 excluded by memory: 36 of 1536 MB”. The test never started, so they are capacity or environment, not a test result. Rerun once g1-m18 has memory headroom.
6. **Worker split of the 32 no-evidence files** is in the last table (g1-m07 12, g1-m18 12, g1-m21 6, g1-m11 1, g1-m02 1). Of them, 16 are the missing-export crashes in note 2.
4. Nothing here was re-run: no tests, cargo or typecheck on this machine, per the brief.
