ready to land: /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H176/stage-1 (gate check pending (train); land AFTER H172 s1 (it is built on s1's test-file files: needs table, run, remote, command) and with --rebase after H131 stage-H92; stage-2 lands after stage-1 and after H131 stage-H92)
ready to land: /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H176/stage-2 (gate check pending (train); land after stage-1 AND after H131 stage-H92: edits the door alias and the catalogue H92 added)

# Result H176: declared runner per test file, file-first repo test (11/28)

Scripts: T/🧰️scripts/H176 (survey.py, gen-declarations.py, apply-policy.py, make-proof.py, build-stage.py, ambiguous.txt). Raw data: W/🗑️generated/H176 (deleted at the end).

## 1. Declared runner (stage-1, 10 files, 4 new)
One place, the test-file policy `🔬️test-file/🔣️.json` (schema-first in its `🧬️schema/🔣️.json`; no second table):
- `runners[]`: the closed vocabulary bun-test, vitest, cargo-test, go-test, python with the extensions each takes, its environments (node, dom, browser, native), the import patterns that make a source a test of it and the needs of the runner (cargo-test: managed `rust`, go-test: managed `go`), the vocabulary of H159's needs (`managed`/`system`/`conditions`).
- `declarations[]`: 27 rows (runner, environment, `paths` = trees or single files, optional `needs`), generated from what each of the 17 238 test files imports (script gen-declarations.py + apply-policy.py): 500 bun-test paths, 1 go, 4 cargo, 7 vitest/browser, 413 vitest/dom, 633 vitest/node. Longest path wins, a path is declared once per runner. The three suite tables (build, caching, process) declare their runner per table row (`runner`, `environment`), the oracle section says `runner: python`.
- `repo test-file <path>` resolves the runner from the declaration only (`🧭️runner/🟦️.ts`: `testFileDeclaredV1`, `testFileDeclaredOrRefuseV1`). A file with no row is refused with the typed bilingual fault `runner.undeclared` naming the table to edit (`policy.home`). The plain bun fallback is gone. A source that imports another runner than its declared one is refused (`runner.mismatch`); a file declared vitest that no declared config includes is refused (`runner.vitest-unowned`); a declared bun file is never sent to vitest by a config. The route now carries `runner` and `environment` (schema Route, Plan).
- Needs: `testFileNeedV1` (H159) now unites the per-file entry, the declaration row and the runner row.
- Law test (`🧭️runner/🧪️tests`): every test file of the checkout (walk of `discovery.roots`, skipping `discovery.skip`) is declared by a row or owned by a suite table (`discoverProcessTestFilesV1`), and no file imports another runner than its row says; every declared path exists; the table is closed (unknown runner, environment outside the runner, duplicate path/row/runner are refused by `readTestFilePolicyV1`).
- Oracle (python 3.14 stdlib `tomllib`/`re`, `🧭️runner/🧪️tests/🐍️oracle`): fixture table of 10 resolution cases (longest path, file beats directory, extension filter, needs union, prefix-is-not-parent, no row), 6 import cases, 4 cargo cases over a virtual file tree, 2 count cases; the TypeScript reading must equal it.
- Final table: `renderTestFileResultV1` appends, for more than one file, `verdict worker seconds file` per file before the totals (bilingual; `table.*` texts).

## 2. Rust and Go (stage-1)
- `.rs` test files (under `tests`/`🧪️tests`) and `_test.go` route to modes `cargo` and `go`. Rust: `testFileCargoSelectionV1` walks up from the file; at each directory the manifest there and the one in `📦️packages/🦀️rust`; the first manifest whose `[[test]]` path is the file gives `repo cargo --store=shared --configuration=prototype -- test -p <crate> --test <name>`, else the nearest manifest gives `-p <crate> --lib`; no manifest = typed refusal `runner.cargo-manifest`. It is `repo cargo`, no new route. `repo test-file --dry-run` prints the command. The run executes it as a child of the admitted Script envelope; cargo's `test result:` lines are summed into pass/fail.
- Go: `go test ./<package directory>` (selection only; not proven that a worker has the toolchain: the runner declares managed `go`, H159 provisions it).
- Limit: the lib selection runs the whole library tests of the crate (no module filter; module paths of this repo are emoji directories, not cargo filters).

## 3. File-first repo test (stage-2, 7 files)
- Door alias `repo test <path>...` = `repo test-file --affected <path>...` (alias row `insert`, schema, door fixture rows, `test` removed from passthrough). The explicit whole-target route for CI stays `repo run <project>:test`.
- MCP: tool `test` takes `files` and is bound to `test-file --json --affected`; new tool `test_target` is the old whole-target `test` (project). `test_file` unchanged (exact files). Vectors updated in the MCP fixture.
- DECISION TO RATIFY: `repo test` used to pass through to the product `🧪️test` CLI ("Run tests for given entities [testable-id-or-uri]"); it is now shadowed by the file-first alias. If that CLI must stay reachable, give it another word.
- Not done: members as arguments (a directory expands to its sources) - H92's `affectedChangedFilesV1` takes files only.

## 4. Proof status
- Proven on a worker: nothing. Two proof batches (T/🧰️scripts/H176/prove.sh: overlay of live test-file + H172 s1 + this stage, run through the production remote port) found no idle machine ("no-idle-machine", all attempts) and a proof slot only after long waits against other lanes; I stopped my own proof process and deleted the overlay and the raw data.
- Only read: every staged file was re-read against its base (diff of stage-1 `🟦️.ts` against s1, JSON files parse under Python `json`, schema edits are text insertions that parse); the Python oracle was written and its fixture JSON parses, but its output was never compared with the TypeScript reading.
- Never ran: `bun test` of `🧭️runner/🧪️tests` (6 tests) and of the updated `🧪️tests/🟦️.ts` (fixture policy rows, vitest-unowned expectation, neutral text list, runner/environment fields), the type check of the new module and the edited route/run code, `repo land check` of either stage, the door, MCP and catalogue tests of stage-2, and every real `repo cargo` execution of a Rust selection.
- Known risks for the gate: (1) declaration rows come from a Python approximation of the suite tables' discovery, so a file the table owns may also sit in a row (harmless) or one the table does not own may be missing a row (the law test lists them); (2) JSON-typed `runners` unions may need a cast in `🧭️runner/🟦️.ts`; (3) H92's affected index and land gate call `routeTestFilesV1`/`readTestFilePolicyV1` and now meet `runner.undeclared` for files without a row.

## 5. Ambiguous files (listed, not guessed): T/🧰️scripts/H176/ambiguous.txt
332 files: 181 vitest files with only a weak DOM signal (declared dom) and 151 bun files that mention a DOM global (declared node; bun has no DOM): to be checked by their owners.
