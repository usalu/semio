# 🔎 Test Sandbox Root

## Root cause

- Thrown in `🧰️framework/🔨️modules/🏃️process/🧪️testing/🏖️sandbox/📁️root/🟦️.ts` (`createTestSandboxV1`) when `root.length > layout.maximumRootLength` (56, `🏖️sandbox/🔣️.json`). Root = `<parent>/<6-char session>/<8-char id>`.
- Suites declared `"scratch": "checkout"` (here `build-workspace-graph-laws`, `🏗️build/🗂️suites/🔣️.json`) get an explicit parent `<checkout>/.cache/test-sandbox` from `processTestScratchParentV1` (`🧪️testing/🗂️suites/🟦️.ts`). An explicit parent is never replaced by `testSandboxParentV1`, so the short host base (`/tmp/st<uid>`) fallback never applied. The checkout path plus 19 chars plus 16 exceeds 56 for any checkout longer than ~20 characters, and so does the snapshot checkout of `repo test-file` (`/Users/ueli/.l/<hash>/s/repo-N`). TMPDIR and the fleet are irrelevant, which is why `TMPDIR=/tmp` and workers failed too. The same table row also routes the taken-memo files (`build-inference-projects`) through the same sandbox call.
- No env var is involved.

## Fix (zero-touch, all platforms, no env)

`processTestScratchParentV1` returns the checkout scratch parent only when a sandbox root fits `maximumRootLength` (read from the sandbox protocol), else `undefined`, so the existing short physical host base (`/tmp/st<uid>`, `<drive>\tmp\st` on Windows, outside managed native parents) takes over. `checkout-test` is unchanged (its tests need the tree inside the checkout).

Changed files:
- `🧰️framework/🔨️modules/🏃️process/🧪️testing/🗂️suites/🟦️.ts` (fix, import of `readTestSandboxProtocolV1`).
- `🧰️framework/🔨️modules/🏃️process/🧪️testing/🗂️suites/🧪️tests/🟦️.ts` (new test: short checkout keeps the parent, long checkout yields, `checkout-test` unchanged).
- `🧪️tests/🕸️graph/🔄️candidate/🟦️.ts` (harness: bindings `followBoundV1`, `ownerRegistryRefusalV1`, `GRAPH_LIMITS_V1`; the failure assertion now prints the primary error instead of an empty `if`).

## Results (`repo test-file`)

| file | result |
|---|---|
| suites `🧪️tests` (process) | 8 pass |
| `♻️taken-memo/🧪️tests/🟦️.ts` | 5 pass |
| `♻️taken-memo/🧪️tests/🧷️pressure/🟦️.ts` | 3 pass |
| `♻️taken-memo/🧪️tests/📏️budget/🟦️.ts` | 5 pass |
| `🧪️tests/🕸️graph/🧊️stale-facts` | 3 pass |
| `🧪️tests/🕸️graph/🌊️seal-under-churn` | 4 pass |
| `🧪️tests/🕸️graph/🩹️repair-rounds` | 32 pass |
| `🧪️tests/🕸️graph/🔄️candidate` | 0 pass, 3 fail (not infrastructure, see below) |
| `📥️source/🔏️closure/🧪️tests/🌳️test-tree` | fails "Short test sandbox root required": `checkout-test` scratch is required inside the checkout, `.test-scratch` too long for this checkout path (not in the requested list, not changed) |
| `🧪️tests/🕸️graph/🧲️adopt-registry` | 2 pass, 1 fail, same cause as candidate |

The membership invalidation fix is therefore verified by all three harness edits and the taken-memo files.

## Candidate and adopt-registry failures: needs a decision in graph implementation

Uncommitted `🕸️graph/📥️load/🟦️.ts` adds a shared round budget: `loadBuildGraphUnpinnedV1` now does `options.roundBudget.used++` and throws `ownerRegistryRefusalV1(... "The owner registry moved at every attempt of the read")` once `followBoundV1({round:used-1,limit:GRAPH_LIMITS_V1.repairRounds (4),sealable:false})==="fail"`, i.e. at the 5th registry adoption. This contradicts the docstring directly above it ("the loop has no count to give up at") and the contracts of `🔄️candidate/🔣️.json` (cases "moves nine times and the tenth read holds", "sixty-four times and no count gives up", "ALL ... forty times") and `🧲️adopt-registry` ("no count of attempts gives up"). With the bindings added, cases 1 to 3 pass and the 9-move case fails with the refusal ("after 5 follow-up rounds"); the other two candidate tests fail only as a cascade (the shared Original admission is closed by the first failure).

Needed change, to decide by the graph owner (not done, impl files are off limits):
- Either remove the `roundBudget.used++` / `followBoundV1 ... throw ownerRegistryRefusalV1` block in `loadBuildGraphUnpinnedV1` (restores the documented no-count contract; tests then pass unchanged), or
- keep the bound and rewrite the three contracts (candidate corpus cases with more than 4 moves expect the refusal; adopt-registry drops the "no count" claim and its docstring) plus the docstring of the loader.
