# Heavy owner discovery escaped the workspace in the child

## Evidence
- Graph service log `host-ce57d8eccc96.log`: `[graph-owner-heavy] ... where:"parent", reason:"Command import escapes workspace: /Users/ueli/Documents/semio/<library>/🏃️process/🧩️artifact-package/🔌️provider/🟦️.ts"` for norm-din4108, norm-din4108-rs, repo-mcp, dsl-derive-rs (framework-rs once ran in the child). Every attempt, every time.
- The path is the live checkout, the child's `workspaceRoot` is the frozen snapshot (`~/.l/3f08/s/repo-N`).
- `owner-vouch` end: `memo 622, checkpoint 0, discovery 14`.

## Root cause
- Raised in `script-inputs/🟨️.mjs` `walkNodeV1`: a module whose `{workspaceRoot}`-name starts with `../`.
- The script provider designation (`artifact-package -> .../🔌️provider/🟦️.ts`) is found through `libraryRootV1() = projectSourcePathV1(LIBRARY_ROOT)`. `projectSourcePathV1` maps the original workspace to the snapshot only inside `withBuildGraphProjectSourceV1(original, snapshot, ...)`, an AsyncLocalStorage scope the parent opens in `loadBuildGraphV1`.
- The owner-facts child (`farm/👷️deriver`) is a separate process: it received `workspaceRoot = snapshot` but never opened that scope, so `LIBRARY_ROOT` stayed the live checkout and every provider module resolved outside its workspace. Nothing in the request told it the original workspace.
- Consequence: the giants fell back to the parent (1,050 s of in-process discovery with 4 GB heap pressure).

## Design
- `📥️load/🟦️.ts` `askOf`: when `options.sourceRoot` is set the request carries `originalWorkspace: root`.
- `farm/👷️deriver/🟨️.mjs`: a request with `originalWorkspace` runs the discovery inside `withBuildGraphProjectSourceV1(originalWorkspace, workspaceRoot, ...)`, the same projection as the parent. Heavy child and the plain farm child share this path.
- Rows the child records now name snapshot files only (same as the parent's), so the existing checkpoint rebase between snapshot roots (`rebaseBetweenRootsV1`) applies to them.

## Files
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️load/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/🔎️owner-discovery/🏭️farm/👷️deriver/🟨️.mjs`
- tests: `.../🏭️farm/🧪️tests/🐘️heavy-child/🟦️.ts` (new test) and `👷️fixture.ts` (reads a projected tool path)

## Tests
- New: "a child works on the project source of the held snapshot": without `originalWorkspace` the child answers the live path (the escape), with it the child answers the same facts as the parent under the projection.
- `repo test-file` heavy-child: 6 pass. The 7th (native owner oracle) fails with "Canonical native dependency owner required: ...fleet-view/📦️packages/🦀️rust", a concurrent native-crate change by others, unrelated.
- farm children: 3 pass.

## Not done, with reasons
- Memo/checkpoint of the 14 owners: the fix removes the live-path rows and the fallback, but I could not prove the reason for `checkpoint 0`. Likely: a giant's rows (70-258k) include the closure of the repository tooling its commands import, which others edit every few minutes; one changed file stales the whole record. That is an own input, not a keying bug. A finer fix (re-observe only moved rows of a giant) is a separate design.
- Inference (702 s / 630 owners): no new plan has run since the stale-reason fix (0 `[graph-stale]` lines in all logs), so no per-owner miss cause is named; keys were not changed blindly. Next: run one plan and read `[graph-stale]` kinds.

## Expected effect
- Giants run in the heavy child (one at a time, 4 GB booked) instead of the parent when the memory plan has room; the parent heap stays small. Next plan log should show `where:"child"` for all four named owners and no "escapes workspace".
