# Native Graph Publication and Output

A fresh native graph used its own language detector, which read `LANG` and otherwise selected English. It could also publish the graph and then return control to the script route on a report-file error. The file write bypassed the declared report name, diagnostics store, retention and exclusive custody used by the existing build report owner. A failed write could therefore turn one fresh graph request into another graph admission.

The native entrypoint now checks command syntax and resolves the registry's language protocol before starting a fresh graph. It admits the stdout path for an explicit fresh policy, honors the last explicit policy, and hands named reports to their storage owner before native publication. The TypeScript graph query validates the declared report name before its plan phase. Valid reports use the existing bounded, exclusively leased diagnostics store and print the artifact path.

The native JSON stream preserves the published pretty-printed bytes and trailing newline using a 64 KiB buffer and the existing interruptible stdout owner. The route returns a terminal exit code after graph publication. Cancellation is observed before output, between buffer writes and while the stdout worker waits for a blocked sink.

The exact Rust encoder and exit tests passed with Python and SQLite `20261216T055600666Z-63949-s0vh9w`. An actual TypeScript source invocation then rejected four invalid report requests, including a split short option and an invalid last report name, before touching the supplied graph control `20261216T055957438Z-70031-pmnkuz`. The expanded encoder qualification includes duplicate graph policy flags, the task-argument delimiter, and both forms of the report selector. The source change follows the active frozen release cut. This qualification avoids publishing a live graph.

The expanded exact Rust output test passed all four output verdicts and ten route selections against the Python encoder and independent SQLite policy `20261216T055957444Z-70030-2o6nxd`.
