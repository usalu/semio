# Native Component Jobs Failure Custody

The reported canonical `repo test-file --lang=en --json` execution on snapshot prefix `sha256:1ea8c6701cff` finished with 0 passed and 16 failed, but the available tool output was truncated and the caller did not supply `SEMIO_TEST_FILE_RESULT`. The original unified session is no longer available to this agent, the current diagnostics partition `tests` directory is empty, and no held snapshot receipt with that prefix was found in the local snapshot receipt directory. The current scheduler journal does not contain a matching component-pass test-file submission. These observations do not prove that no external artifact exists, but do not recover the failure.

The retained stack frame at `component-pass/🟦️.ts:1566` is the generic owned continuation that calls `executePasses` after acquiring Cargo inputs. Many setup, execution and cleanup errors propagate through it. The shared 0/16 result and unnamed teardown do not by themselves identify a failing gate or justify a production or fixture edit.

The existing declared `native-component-jobs` suite covers exactly the one named jobs test file and declares two owned native-admission launches. It has no `testNamePattern` and no other registered filtered suite was found for that file. `repo test-file` accepts file selection, not a per-test name pattern; `--bail` acts on files. Running raw `bun test -t` would not reproduce the original admitted suite and issued invocation. A genuine narrower rerun would first need an explicitly registered suite carrying the same launches, capabilities and one `testNamePattern`; no such declaration was changed here.

If a later coordinated canonical rerun is authorized, give it a unique `SEMIO_TEST_FILE_RESULT` path under this ticket’s generated directory and capture both full stdout and stderr separately. The JSON result is atomically written but includes only the configured bounded diagnostic tail; it is not itself a cryptographic signature, so do not equate it with a signed custody receipt. Bind the actual snapshot, terminal and any separate first-party custody record before attributing the result. Inspect the first complete failure and its original exception before editing. A narrower suite or result-capture mechanism requires its own normal source/receipt validation.

No rerun, collector, runtime change or process action was performed in this audit.

The full-suite capture form, for a coordinator to use only after priority admission, is:

```sh
ticket="$PWD/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️31/GET-CAD-WORKING-END-TO-END"
SEMIO_TICKET_DIR="$ticket" SEMIO_TEST_FILE_RESULT="$ticket/🗑️generated/native-component-jobs-verdict.json" repo test-file --lang=en --json -- '🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🧪️tests/🏃️jobs/🟦️.ts' > "$ticket/🗑️generated/native-component-jobs-stdout.log" 2> "$ticket/🗑️generated/native-component-jobs-stderr.log"
```

Use a new exclusive attempt label and guard against preexisting output before launch; the shell redirections shown alone do not supply exclusivity. This is the original full canonical suite, not a filtered case, and the result file is not signed.
