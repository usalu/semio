# Managed release authored planning progress

The normal managed frozen release emits one `[release-authored-plan]` progress row after the artifact owner's existing recheck and before acquiring the target recipe lease. Fields are the authenticated frozen source digest, plan digest, selected unit count, and deferred unit, Rust source and data file counts. The closed schema keeps raw paths, environment values and compiler messages out of this row.

The artifact owner projects its existing admitted units and deferred map. The observer adds no checkout or Cargo graph scan, graph capture, recipe check, or storage operation. Release retries share the same reporter. The first successfully admitted production plan supplies the row. The line certifies authored admission, with generated obligations still outstanding.

- [Managed release reporter](/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/🔨️build/📦️release/🟦️.ts)
- [Artifact planning and production owner](/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🟦️.ts)
- [Neutral fixture and isolated production wiring test](/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/🔨️build/📦️release/🧪️tests/authored-progress.test.ts)

The existing fallback launches the host Cargo chain without a managed artifact-plan admission record, so it emits no authored-plan row. A standalone command in another process would still need a held planner port or runtime authority for the frozen cut and existing compiler store.

Verification covered two authored progress tests, including the actual release callback wired to a mocked planner, the prior retained reader and release handoff fixtures, two framework authored-plan tests, and scoped `git diff --check`. The neutral SQLite oracle independently projects the progress line, checks duplicate reporting, and confirms that private paths and environment values stay out. No Cargo or release installation was run.

The real managed replacement on `1b5fee0cd1e1` emitted one closed `[release-authored-plan]` row for 626 selected units and deferred inputs for seven units, five Rust sources and 17 data files. Source admission finished at 587 of 587 workspace units. The row established authored admission before the compiler lease. Generated verification and signed publication remain pending.
