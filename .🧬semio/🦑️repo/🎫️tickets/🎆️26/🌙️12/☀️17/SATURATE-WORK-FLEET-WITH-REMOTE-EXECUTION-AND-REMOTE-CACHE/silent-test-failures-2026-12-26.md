# 🩺️ "Failed" without a test run: g1-m02 and g1-m11 (2026-12-26)

## Cause (read, not inferred)

Both workers lack the managed tool **bazel**. The suite `build-remote-execution` declares `tools: ["bazel"]` (🗂️suites). `runProcessTestSuiteV1` resolves suite tools before it starts a file and throws; no test program ever starts. `repo test-file` turns the throw into a row `status: "failed"`.

Row of my reproduction on g1-m11 (26.12. ~05:49 CET, `repo fleet run --on g1-m11 --memory=768 test-file -- …/🚀️offload/🔌️client/🧪️tests/digest.test.ts`), exit 1:

    "error": "[toolchain] The pinned test tool bazel is not provisioned on this host (tried: SEMIO_TOOL_BAZEL, …/.cache/b/t/m/bazel/bin/45e9388abf21d110/bazel); run `repo tools setup all`. …"
    "tail": "[capacity] admitted test-file: 1 job(s), 768 MB reserved …"

Control, same worker: `…/🌡️host-capacity/⏳️unit-waits/🧪️tests/🟦️.test.ts` (tools: python) passed, exit 0.

Ruled out: signal, memory warden, memory (4.3 to 7.8 GB available at admission), pipe, node_modules, sandbox.

### Why nothing was printed

1. The throw is not child output; the runner keeps it only in `row.error` of the JSON verdict.
2. A pooled run prints `failed (2.4 s)` and never the row's error.
3. The operation worker builds its fault from stderr (else stdout); the client returns the fault alone and drops `result.tail.stdout`, where the JSON verdict is.

### Why the needs check did not catch it

`testFileNeedV1` unites table, row and source needs, **not the suite's `tools`**. So bazel was neither provisioned nor reported as unmet.

### Why the two workers have no bazel (declared policy, read)

The stage `tools` of a fleet machine runs `repo tools setup all <role>` (`readyToolsRoleV1`), and the role `worker` in `🧰️tool-setup/🎯️role-scope/🧬️schema` has **no group `bazel`**; its test fixture states that bazel is outside the worker role. So the regular setup never installs it, while workers take test files of 11 suites that need it. A ticket note of this month records a worker provisioning 20 tools, "excluding only Bazel for the worker role".

**Why other workers have it (inferred, not proven):** they were set up before the role existed or someone installed it by hand. Their setup records and tool folders are `protected` for the fleet gate (`listing`, `read`), and the `log` tails of g1-m07 and g1-m11 (service, worker-status, attempts, notes) carry no tool setup lines. So no record shows when g1-m07 got it.

`tools setup toolchains <ids>`, which the needs check used, cannot install bazel either. g1-m02 also sits in stage `native` (hub's `fleet status`: attempt 599, frozen Cargo preflight), so its `tools` stage does not run at all; only the on-demand provisioning of the stage would give it bazel before that is repaired.

## When and where (wide run B, `🗑️generated/wide-run-b`)

| worker | silent verdict lines | distinct files | first | last | passes there | passes of bazel suites |
|---|---|---|---|---|---|---|
| g1-m02 | 244 | 190 | 25.12. 04:20 | 25.12. 21:21 | 298 | 0 |
| g1-m11 | 226 | 193 | 25.12. 03:57 | 26.12. 05:22 | 95 | 0 |

(local time of the hub, from the batch ids.) Every silent line is `build-remote-execution`, plus one `build-remote-cache`. Not time-, load- or order-dependent: other suites pass directly before and after. **Still happens today** on g1-m11 (reproduced). g1-m02 was not touched today (another session works there). g1-m07, g1-m15 and g1-m21 ran the same suite with real output.

The 14 entries with an empty `first` on other workers are **not** this fault (other suites: build-cas, build-host-capacity, cargo-unit-cache-processes, …). Their output was not examined.

The control runs on g1-m21 / g1-m14 did not happen: g1-m21 refused by queue order on all attempts, g1-m14 was not reached.

## Verdicts that are worthless

* Every `failed` from **g1-m02 or g1-m11** for a file of a suite that declares bazel: `build-doctor-preflight`, `build-incremental`, `build-incremental-concurrent`, `build-remote-cache`, `build-remote-execution`, `build-bazel-sessions`, `-execution`, `-evidence`, `-snapshots`, `-host`, `-contracts`. Start of the window unknown (earliest seen 25.12. 03:57).
* In wide run B: the 312 files in `silent-test-worthless-verdicts-2026-12-26.tsv` (worker, file). They say nothing, neither red nor green. 41 of them passed on some worker in the same run.
* The other silent-exit paths (missing tool on any worker, exit 3 for capacity or an unmet need) were also reported as `failed` by `repo fleet run`; how often outside this run is not measured.
* Passes are not affected.

## Fix (staged, not live): `~/.local/share/semio/silent-test-stage`

28 files (10 new), `stage.json` with base hashes. **Order: common-batch-5a (contains batch 4) → common-batch-5b → silent-test.**

Shared files:

| file | with | this stage is |
|---|---|---|
| `🛰️remote-operation/🔌️client/🟦️.ts` | 5a | on top of 5a (same bytes as batch 4) |
| `🛰️remote-operation/🧬️schema/🔣️.json` | 5a | on top of 5a (same bytes as batch 4) |
| `🚉️land/🔬️gates/🟦️.ts` | 5b (identical to land-remote-gates-stage) | on top of 5b |

No other file is shared with 5a, 5b or land-remote-gates-stage.

Other staged, unlanded stages that touch files of this one, to be merged by whoever lands second:
* `suite-law-deadline-stage` (24.12.): `🔬️test-file/🏃️run/🟦️.ts` (output scope; different lines, not merged or tested together).
* `g1m03-layer1-merge`: `🔬️test-file/🔣️.json` and its schema (not examined).

The overlap with `ready-serves-stage` is **gone**, and so is the digest question of `🚦️ready`: this stage no longer contains any file of `🛰️sidecar/🚦️ready` or `🧰️tool-setup`.

* (a) Suite tools are needs of the file: provisioned first, else `skipped` + `unverified`. bazel is set up with `tools setup bazel`.
* (a) The role `worker` stays without bazel (**decided: deliberate**). The earlier change to the role and to the inputs of the `tools` stage is **out of the stage**. A worker installs bazel on demand, before the first suite that declares it.
* (a) **On-demand install honours disk and memory:** the disk need is the tool setup's own rule (`toolDiskNeedV1`: bazel 512 MB peak + 2048 MB reserve = 2560 MB), memory is `needs.provisioning` of the test-file policy (512 MB above a floor of 2048 MB). When it does not fit, nothing is installed and the file is `skipped` + `unverified: managed tool bazel`; the reason with the numbers is printed. Both `repo fleet run` (`no-result`) and the hub offload then ask another worker; the worker is not counted as faulty. By that rule g1-m11 (about 12.5 GiB free) has room.
* (b) A program without a result is `not-run` / `fault` with exit code, signal and last output; `repo fleet run` answers `no-result` and asks another worker; a worker with 3 in a row takes no test file for 15 min.
* (c) The error of a failed or faulted file is printed.
* Land gates: a fault row is `notVerified`, and a gate that has one and no real failure is `unverified`, never passed or failed.

## Tests (26.12., hub, one bun file at a time, nice 19, 60 s bound, scratch view of live + 5a + 5b + this stage)

"base" is the same view without this stage.

| test | with stage | base |
|---|---|---|
| new `🩺️program-end/🟦️.ts` (fixtures + Python oracle) | 22 pass, exit 0 | new |
| new `🩺️program-end/🏃️run.test.ts` (incl. no room on disk / in memory) | 4 pass, exit 0 | new |
| new `🚑️retry` (hub offload asks another worker, also for unmet needs) | 4 pass, exit 0 | new |
| new `🛰️remote-operation/…/🚑️no-result` (mapping, hold, client retry) | 4 pass, exit 0 | new |
| new `🔬️checkout-test/…/🚑️program-hold` | 1 pass, exit 0 | new |
| new `🚉️land/…/🩺️program-fault` | 4 pass, exit 0 | new |
| test-file `🔭️tool-binding`, `🧰️needs` | 3 and 19 pass, exit 0 | not run |
| test-file `🌐️remote` | 25 pass, 1 fail, exit 1 | same |
| test-file `🧵️pool` | 17 pass, 1 fail (real children, needs the real checkout), exit 1 | same |
| land `🔬️gates` / `🧩️per-file` | 5 and 6 pass, exit 0 | same |
| land `🧪️tests/🟦️.ts`, name filter on verification, capacity and rows | 5 pass, exit 0 | same |
| land `🧪️tests/🟦️.ts`, whole file | not finished in 60 s (exit 142) | same |
| operation `cause`, `states`, `waiting`, `no-cut`, `failure-tail`, `momentary-turn` | all pass, exit 0 | same |
| operation `🟦️.ts` (*) | 38 pass, 2 skip, 3 fail, exit 1 | same |
| checkout-test `🟦️.ts` (*) | 62 pass, 2 skip, exit 0 | same |

(*) run with the live test-file texts: the scratch view cannot load two versions of one text catalog.

After the removal these were re-run: `run.test.ts`, `retry`, `program-end`, `needs`, `tool-binding`, `remote`, `pool`, checkout-test main, and the policy, schema and text tests of the main test-file file (7 pass, 1 fail: the unused `subtree.usage` text, same without the stage). Counts above are current.

### Still to run

* The whole `🔬️test-file/🧪️tests/🟦️.ts` (over 60 s; 5 of its tests also fail without the stage) and the whole land `🧪️tests/🟦️.ts`.
* typecheck, the gate, a real remote run of the staged code. None ran (hub).

## Not verified

* **One exception to "never red":** with `--remote-only`, an `unverified` row is still reported `failed` after all workers were asked. An existing test demands it ("remote-only CLI exits failed for a skipped remote worker receipt"); I did not change that contract.
* The real disk/memory probe (`room`) has no test with a fake volume; only the decision around it is tested. On the hub it answers "fits" for bazel.
* That `repo tools setup bazel` succeeds on g1-m02 and g1-m11.
* g1-m02 today (nothing was run on it).

## Also

* Claims of `silent-test` still held (staged changes pending): `🔬️test-file`, `🛰️remote-operation`, `🗂️suites/🏃️run/🟦️.ts`. Released: `🧰️tool-setup/🎯️role-scope`.
* The bazel setup on g1-m11 is done by the coordinator; I ran none.
