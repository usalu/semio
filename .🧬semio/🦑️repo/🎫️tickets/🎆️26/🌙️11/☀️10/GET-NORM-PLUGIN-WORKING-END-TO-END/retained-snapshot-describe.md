# Retained Snapshot Describe

`components describe` accepts `--snapshot-root <absolute-path>` and forwards the selected path to the existing component driver. The existing driver checks that the directory is a managed checkout snapshot, enforces equivalence with a non-live Original source root, holds the snapshot, and validates its digest before building. Describe still uses write mode and the existing publication and receipt authorities. Omitting the option preserves ordinary snapshot capture.

Schema-backed neutral argument cases cover absolute paths, option order, missing and relative values, and duplicates; Node parseArgs and Ajv independently validate the argument cases and result contract. The driver route regression checks forwarding, write mode, and the existing provenance gates.

The two live-tree test files passed through the registered light Bun tool: 16 tests, 0 failures, 96 assertions. This does not provide an immutable source snapshot. Two managed `repo test-file` attempts reused snapshot `eda16d43bfc6`, which contained the new tests but the old driver and omitted the new schema, so those runs failed and did not verify the live implementation. Its lane receipt identifies generation 207 via the journal, with 21 seconds lag and 17 pending entries; the specific cause of the missed files was not established.
