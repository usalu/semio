# Graph report-name help

The shared authored `--file` option now identifies a `name.json` basename, its 1–64 character ASCII stem and the owned report store; both compact runtime catalogues were regenerated from the authored source. Graph, show and the other operations using the shared option retain their existing report owners and output paths.

The TypeScript graph query calls `repositoryBuildReportNameV1` before graph loading, but only after outer runtime admission. Native graph routes use their own Rust report owner and can be dispatched before that TypeScript boundary. Moving the check ahead of capacity admission safely requires one shared early native/TypeScript dispatch contract and parity across those owners; this change does not alter dispatch or fallback selection.

The language-neutral name corpus checks the actual schema subset validator against independent Ajv and SQLite, including length limits, traversal, an absolute path, Unicode and extension case. It also checks the authored option against both compact catalogues. Run `20261229T154308868Z-10854-04ffez` passed one test and 36 assertions. The already installed native binary must be rebuilt through the normal owner before its embedded help reflects this source change; no build was started.
