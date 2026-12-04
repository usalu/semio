# Native test-file suite table reads

The planner now uses the shared bounded JSON reader for checkout suite tables. The existing 256 KiB metadata limit, closed table schema, suite identifier uniqueness check, declaration order and validation traversal remain in force. The reader now checks cancellation while decoding tokens as well as during schema traversal. Valid UTF-8 input can reuse the file buffer directly.

On the five real suite tables present at the time of measurement, both readers returned identical documents and identical validation progress. Twenty interleaved pairs in an optimized Rust executable measured median decode-plus-validation time of 9.38 ms for the previous reader and 2.52 ms for the bounded reader. This measures the table phase. The full public command also reads other files and plans the selected tests. The 18 original planner unit tests and the two independent JSON decoder tests passed. A frozen integrated CLI passed all eleven public planner checks. A scoped Windows physical audit returned no excesses for the test-file planner, installer and schema validator. [Table benchmark](measure-test-file-table-reader.py)

While qualifying the compiled-help release, the live checkout retired one of the five suite registrations. Both the installed binary and the new release then handed the test-file command to the script because the complete policy file no longer matched. The updated native planner reads checkout registrations as data, validates the live policy against its closed schema, and admits the change only when every other policy field still agrees with the compiled rules. Ambiguous duplicate table identifiers defer to the policy owner. Suite rows carry the live table and owner names.

The policy regression failed before implementation and passed afterward. The native suite now passes 19 tests. The independent TypeScript policy reader accepted the new registration and rejected its invalid identifier. Frozen macOS debug candidate b31c974ac3e7434b59e14bec2b473494f9b36b331a00bc47a754beec886c8862 was built with the live four-table checkout and ran against the immutable five-table release checkout. Six public English/German comparisons matched the source-matched optimized reference and reported native handler ownership, including both refusals and execution planning for the extra hub-cad-acceptance suite. No release activation includes this later change yet. [Public cross-check](verify-live-table-policy.py)

The final table-policy candidate also passed all eleven live public planner gates. Its Windows planner source footprint was 173,989 bytes over ten files and 1,366 active lines. The preceding four-table standalone debug executable could not serve that five-table selection: its fallback expected a full native installation. Consequently the paired dry-run evidence establishes successful cross-checkout ownership; no end-to-end speed ratio is reported for that failed baseline.

## Checkout-specific execution requirements

The installed Rust planner gave up native dry-run routing whenever the checkout changed the per-file list of runtime prerequisites. The read-only plan never evaluates those prerequisites. Matching the entire list therefore prevented an unrelated test registration from getting its normal native dry run.

The next frontend validates the checkout policy against the same closed schema and permits a different per-file prerequisite list for dry runs. It continues to require the exact condition definitions and system tools. Execution still requires the full corresponding policy to match. A regression test failed before the change. All 20 Rust planner tests passed after it, and two independent policy checks passed 55 assertions with the repository validator and Ajv. The older negative test had used a valid unscoped project name to represent an invalid name. It now tests an empty name, which the authored schema rejects.

The public process proof used a writable fixture populated from verified release rows. It removed the stale snapshot-closure entry and assigned a tracked-checkout condition to a real probe. In English and German the candidate produced the same plan bytes as the installed release produced before the changes, and its process profile identified the Rust handler in both cases. The live configuration will be corrected after the supporting binary is installed.

## Installed release acceptance

Generation `ac1aed91e425` passed the English and German altered-prerequisite process checks. The live checkout declaration law then identified exactly one obsolete tracked-checkout condition. After removing that condition from the snapshot closure test, both installed dry runs selected the Rust handler and gave identical plan bytes. The live declaration and prerequisite suites passed all 12 tests and 186 assertions.

## Empty affected execution

The installed release fell through to the script runtime for an empty affected directory after a schema-valid edit to the per-file prerequisites. The rebuilt public executable returned the expected empty execution receipt in both English and German. Adding a real Go test to a second directory in that same fixture sent the request to execution. All 20 planner tests passed. This change is verified in the local candidate and awaits release.
