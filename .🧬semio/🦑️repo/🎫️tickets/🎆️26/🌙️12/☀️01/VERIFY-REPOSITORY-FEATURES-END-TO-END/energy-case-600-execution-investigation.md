# Native Energy BESTEST Case 600 Execution Investigation

2026-12-01. Verdict: **not executed; no native heating or cooling result and no physical accuracy verdict**.

The committed annual 600 oracle gives heating 4324.7442 kWh and cooling 6044.0586 kWh, with relative tolerances 20% and 10% respectively. The input audit in `energy-bestest-gate.md` established that the EPW SHA-256 is `1d0402144460a26265555a18a9cdfe4f0f7d9b4f57d6194847af7959b518571f` and matches the reference. These are reference values, not simulator results.

The feature's expanded scenario is `annual-energy-600`. The native adapter's subject first checks committed model bytes against the current builder, parses the committed weather, executes `run_preborn_factory` using `bestest_job(..., 3)`, writes the native result artifact, then compares both annual values using those tolerances. The subject itself performs the numerical comparison. The full parity coordinator also applies the feature's ordered JSON profile; its behavior must be interpreted separately from the numerical judgment.

The supported `cases` entry forwards selectors to `selectCases`. The latter accepts owner, owner-root, case directory and project; implementation filtering is separate. `runPhases` invokes `executeOne` for each case with only level, role and implementation, and `executeOne` obtains its entire plan through `planExecution`. No scenario selector is forwarded there. Therefore `--case 🏛️simulate-bestest-energyplus` selects the authored feature, not the 600 row; long includes eight annual, two peak and two free-float simulation rows, alongside quick scenarios. A handcrafted plan or direct generated-host invocation would bypass the owned invocation and resource-control path and was not claimed as an authorized test entry.

A read-only inventory of `.cache/b/o/m/tests` traversed 149 directories and found no filename matching `semio.json`, `bestest`, or `annual-energy-600`. This does not prove that no binary exists anywhere, or its freshness; it establishes no reusable result in the retained test artifact tree inspected. The repository's native execution path normally materializes and prepares its host through the shared Cargo ingress before execution, and no trustworthy current cached host was identified.

At inspection, `repo capacity status --lang=en` reported approximately 4.0 GiB available, negative managed spare, 2.8 GiB swap, load 10–12, multiple running Cargo/graph jobs and queued work. A cache-status probe was cancelled when it began build source admission. Given that pressure, the lack of a supported single-scenario selector, and the request to avoid duplicate graph or compilation jobs, the twelve-simulation feature was not started. A lightweight Python tool probe also queued behind managed capacity; it was not used as evidence.

Next: implement a genuine scenario selector through the test plan and owned execution path (with its language-agnostic test), or use an already-authorized runner selection if one is exposed; then run the native subject for `annual-energy-600` under normal resource admission, capture the subject artifact and compare its weather digest and annual values to the committed reference. Alternatively run the full registered feature when capacity is available. Do not infer native agreement from the oracle audit.

## Focused owner test and smallest legitimate change

The energy model's registered `test` target forwards to its Rust package; its only BESTEST-specific target is `test-bestest-regenerate`, which mutates fixtures. The package's Cargo manifest does not declare the repository test host, and the BESTEST adapter is an adapter source linked into a generated host, not a Rust libtest in that package. Thus no existing exact owner test invokes the adapter. Duplicating the simulator calls as a new libtest would be a different test, not a direct execution of the registered adapter.

The smaller long-term change is to support an exact expanded `--scenario annual-energy-600` selector in the existing case runner. Parse and validate the selector in orchestration, propagate it through both oracle and subject `executeOne` calls to `planExecution`, filter the level-admitted expanded scenarios by exact ID, reject unknown IDs and IDs outside the selected level, and include the selector in the output/cache key. Preserve the existing owned invocation, cancellation, Cargo admission and fixture resolution. The case-selection diagnostics must distinguish no case from no scenario; ensure the oracle, subject, summary and parity all see the same selected row. Add language-agnostic feature examples plus tests for exact match, outline expansion, missing IDs, level mismatch, and distinct cache identities. The resulting intended entry would be the existing `cases <owner> long --case 🏛️simulate-bestest-energyplus --scenario annual-energy-600`; it is not supported today. A direct subject facet can expose the adapter's own documented tolerance verdict and written artifact without asserting exact equality of the complete EnergyPlus and semio documents. A complete differential runner also needs a comparison profile that represents the declared metric tolerances rather than ordered whole-document equality.

The retained `verify-energy-600-runner-contract.mjs` read the current files and passed its source assertions in the Node REPL: case selection has no scenario flag; the selector is absent from both execution and plan calls; the plan filters by cumulative level and its cache identity has no scenario; the adapter registers the expanded annual handler and compares heating and cooling; and no owner BESTEST validation target or host dependency exists. This is a source contract check only, not a test of a proposed implementation or a native simulation. No product files were changed.

## Selector implementation and validation

The repository case runner now accepts `--scenario <expanded-id>` for one selected case. It validates unknown IDs and levels before either host phase, filters the plan, forwards the same ID to both roles and includes it in the cache identity; existing invocations keep their previous cumulative-level behavior and unchanged cache key. The argument router preserves scenario IDs that happen to equal a level name.

The neutral JSON fixture and Gherkin outline are tested against the implementation and Ajv. `repo test-file` passed eight tests, including the expanded 600 row, unknown and out-of-level errors, cumulative behavior and cache distinction, on g1-m01 (snapshot `sha256:7a763a123188`). A targeted `repo typecheck` was cancelled before it ran: it requested sixteen stale generated owners and waited for capacity; its mixed snapshot is not a typecheck pass.

The intended managed subject command from repository root is:

```
repo ./🧰️framework/🛍️products/🦑️repo/🔨️modules/🧪️test/📜️script.ts cases '✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any' long --facet subject --case '🏛️simulate-bestest-energyplus' --scenario annual-energy-600
```

This command is a newly implemented, source-tested execution path, not yet validated end-to-end. Native execution remains open: most recent local admission reported 4606 MB available, -6226 MB managed spare, a running Cargo orchestration waiting for growth, and a graph job. No annual subject or EnergyPlus comparison ran; no claim of test authority beyond the focused selector tests is made.

A subsequent extra plan-integration test was queued but its run was cancelled after remote admission failed and local admission waited under swap pressure; that unverified addition was removed. The eight-test version above remains the delivered focused test.
