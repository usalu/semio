# XLSX End-to-End Verification

## Workbook checks

- The TypeScript workbook, SQLite snapshot, and Stdio artifact contract suites passed 333 tests. The local Bun runner was used while the repository build graph was waiting for host memory.
- The independent openpyxl and lxml replay passed every workbook pair. It reproduced four Strict and Transitional files byte for byte, replayed twelve Base worksheet and cell fixtures, and verified the unreferenced shared string and the 9,360-cell grid.
- The shell tests for selecting an export target after a document retires passed all five cases. They cover keeping the active live document, falling back to another live document, and returning to the primary session once all spawned documents have retired.
- The saved and resaved workbooks from the final English journey and the saved German workbook all reopened and recalculated with Artifact Tool. Each contained the edited value `400`, the formula `=SUM(B2:B3)`, its result `1600.5`, the matching cross-sheet result, and the original text on the renamed `Memo` sheet.
- The browser workbook oracle runs directly from the ticket so concurrent runs have independent inputs. A successful export returned `1600.5` in both its saved formula cache and the independent `formulas` calculation. A missing input produced the subprocess error with the original `FileNotFoundError`.

## Browser checks

- See [Grid and clipboard verification](codex-grid-clipboard-check.md) for the current English and German results and the clipboard formatting boundary.
- The browser uses the published Office component with SHA-256 `abd1c3f4f58837bd1cde57085a1845c3e154ed639534cc7aadacca816815512d`. The workbook Rust source and Office assembly files predate that publication.
- The acceptance wrapper now returns the result of the steps selected on the command line. An unknown step exits with status 2. A full run or `--verdict` still requires every step to have passed.
- The first fresh English journey passed 56 of 57 checks. It saved the intended percent style through the staged formatter after the inline percent field's parent expanded without a rendered cell. The harness now retries the exact ancestor path in the virtualized Details tree and still requires the inline field to succeed. The saved workbook, the reopened workbook, the resave after browser reload, and the archive passed their content checks in that run.
- The final English journey passed 57 of 57 checks with an empty fault list. Both number formats were applied through the inline fields. After the last workbook closed, the export command returned the expected no-document notice and there was no download. The harness waits for each split tab to retire and distinguishes an unavailable export control from a command that explicitly refuses without a document.
- The German workbook feature suite passed 94 checks. It verified the 51-row Strict workbook stayed mounted and scrolled to its last grid rows, Strict export preserved its namespace and untouched cells, and malformed or foreign packages were refused without disturbing the live editor.
- The English focused I/O journey passed. It applied both number formats through Details, compared the exported and reopened natural workbooks with openpyxl, closed the copy, and exported from the remaining live workbook. It reopened the original through its exact local catalog entry and independently verified `888` and the cached and recalculated `2088.5` after importing the edited document archive.
- The final German History replay passed 71 of 71 checks with an empty unexpected-fault list. The runtime keeps the exact document port through command and retained-job completion before letting retirement proceed. The actor-backbone suite passed all 11 tests, including a job completion that sends while the originating port is closing. See [History conflict recovery](codex-history-conflict-recovery.md).

## Native verification

All 250 native tests passed with no failures across the XLSX, Base, Strict, Strict mutations, and Transitional packages. The graph-free `repo cargo` entry point ran the locked workspace tests after the repository graph could not admit the capacity requested by the full target or its owner-only variant.

The final replay used the fixture after its debug statement was removed in the shared tree. The Base I/O laws, grid pick, and fixture close and retirement cases all passed. See [Native fixture audit](codex-native-fixture-audit.md) for the debug output that produced unreceipted allocations during the first native run.

A parallel edit split the `original-typing` crate while Cargo was reading the workspace. A shared-tree update had already added and locked the dependency by the time the first compile diagnostic appeared. The Cargo entry point detected the changed source and restarted with the updated files while retaining its capacity grant.

## Verification scope

The focused browser journey ran the XLSX I/O scenario against the published S development host. The full Hub I/O matrix and broad workspace typecheck were deferred while the repository build graph was waiting for host memory. The ticket's changed files passed `git diff --check`, and the acceptance wrapper passed `zsh -n`.
