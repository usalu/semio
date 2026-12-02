# Offload memos in the repository root (rc 75)

## Root cause
`offload-reachable.json` / `offload-declined.json` (written by `writeOffloadMemoV1`, rewritten every few minutes) sat tracked in the repository root. The source snapshot enumerates every top-level file (`rootFiles: "*"`), so each rewrite was a change of a "used" file and every concurrent `repo` command ended with rc 75 ("N files changed on the live tree while it ran").

The memo root of the checkout-test offload was the checkout root itself:
- `rust-change/gate`: `offloadCheckoutTestV1({root, memoRoot: root, ...})`
- `land/remote`: `offloadCheckoutTestV1({root, memoRoot: root, ...})`

Both reach `openOffloadSessionV1({root: memoRoot})`, which writes `reachable`, `declined` and `store-full` memos to `join(root, "offload-<name>.json")`. The rustc wrapper, the build-script offload and the two OS plugin callers pass the unit-cache or `.cache` directory and were fine; `test-file/remote` already used `<root>/.cache/f/offload-test`.

## Fix
1. Callers: `checkoutTestMemoRootV1(root)` (`<root>/.cache/f/offload-test`, git-ignored via `.cache`) in `offload/🔬️checkout-test/🔌️client`, used by the rust gate and by landing.
2. API guard: `offloadMemoRootRefusalV1(root)` in `offload/🚦️admission` answers `relative` (not absolute) or `checkout` (holds `.git` or `.cargo/config.toml`). `writeOffloadMemoV1` and the linker memo in `offload/🧰️toolchain` throw before touching disk, so a future caller fails loudly.
3. `manageV1` (`--semio-unit-cache <cmd>`) no longer resolves a missing `--root` to the working directory; it throws.
4. Snapshot: the memo file names are `excludedSegments` of `snapshot/🔣️.json`, and `snapshotJudgeV1` ignores recorded used paths outside the closure (`snapshotInClosureV1`), so a stray memo can never count again. Root `.gitignore` gets `/offload-*.json`.
5. The two stray files were removed from the root (they are tracked, so the archivist commits the deletion).

## Tests
- New `offload/🧪️tests/🧷️memo-root` (JSON corpus, Python oracle, TS): guard vectors, write refusal leaves the directory untouched, linker memo refusal, rust gate and landing pass the cache memo root.
- `snapshot/🧊️frozen/🧪️tests`: memo files in the live root do not void a result.

## Results
- `repo test-file offload/🧪️tests/🧷️memo-root/🟦️.ts`: passed (4 pass, 0 fail, on a worker).
- `repo test-file offload/🧪️tests/🟦️.ts`: passed (42 pass, 0 fail, on a worker).
- `snapshot/🧊️frozen/🧪️tests/🟦️.ts` (new judge test) and the untouched `snapshot/🧪️tests/🚷️closure-roster/🟦️.ts` could not run: both stop with "Short test sandbox root required" when no worker is idle and the file runs in this session's checkout path. Not verified.
- An old-code process rewrote `offload-reachable.json` once at 11:11 after the first deletion; removed again.
