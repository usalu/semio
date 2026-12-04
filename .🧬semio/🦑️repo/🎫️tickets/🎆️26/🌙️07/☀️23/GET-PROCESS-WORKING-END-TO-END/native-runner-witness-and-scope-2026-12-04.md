# Native Runner Witness and Scope

The runner now accepts an explicit unique `--tag` and repeatable `--case` options to select History, centered Mesh, or Metal without launching unselected cases. The original no-argument and `graph-recheck` invocations retain their directories and selections. The workspace recovery dependency refers to the unchanged script name and default directory.

A zero child exit now also requires a terminal Rust test witness. History and centered Mesh require their exact test name and a one-passed, zero-failed summary. Metal retains the full `--lib` scope and requires a nonempty collection of passing test lines matching the zero-failed summary count. Failed output and zero-test runs are rejected. Only the existing recognized source-snapshot-not-started error is retried.

`native-runner-witness-cases.json` defines twelve neutral cases, and `test-native-runner-witness.py` compares the implementation with an independent SQLite oracle. The light test passed, including original invocation selection, isolated History plus Metal selection, invalid and duplicate options, preserved Metal lib scope, and an actual mocked zero-test child exit being rejected. No heavy retry was started.

The managed retry native-history-metal-retry-2026-12-04 is live. It starts History first and proceeds to the full native Metal library suite, which limits concurrent graph captures under current host pressure. The previous History and Metal processes were confirmed gone. The separate centered Mesh owner remains live.

### Router authority and native clipboard retry

The managed native router suite ran exactly `router_fault_close_requires_nested_writer_authority`, which passed with 16 filtered tests and exit 0. Started the independent `native-host-after-router-d1204` lane to exercise the clipboard Pack fixture through both host WIT and host imports. Its harness requires both named test executions and rejects an empty selection. The clipboard verdict is pending.
