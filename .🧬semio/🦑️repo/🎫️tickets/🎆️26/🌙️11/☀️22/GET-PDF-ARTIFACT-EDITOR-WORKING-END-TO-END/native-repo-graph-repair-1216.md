# Native Repo Graph API Repair

The recorded local native CLI run `20261216T064413436Z-22656-ty664e` reported five compiler errors: the parent script runtime called an unavailable `native_graph::reports_to_file`, the current-graph reseal omitted the registry argument, and both fresh-graph JSON writes omitted the cancellation callback. The live source still contained those discrepancies when inspected.

The graph module now exposes a parent-visible delegation to its existing output predicate. Both JSON paths pass their existing cancellation callback, and current-graph reseal passes its existing registry. The existing language-neutral `graph-output.json` fixture and Rust output tests cover file-option detection, output and cancellation; those tests were not run in this repair.

No native compilation was started under the current capacity constraint. Managed lightweight syntax checks could not execute: the pinned nightly and the installed stable toolchain both lack `rustfmt`. Their managed run IDs are `20261216T075318808Z-49529-x84v1v`, `20261216T075318809Z-49527-oi3ibl`, and `20261216T075344818Z-51129-hciws4`. Consequently the source repair still requires a native compiler verification. This diagnosis concerns the recorded local compiler errors; it does not establish a cause for any remote run.

The later `rustc` AST-only invocations `20261216T075431790Z-53223-o9tv3x` and `20261216T075431801Z-53222-9xwq06` were classified as 3,584 MiB Cargo work by the installed command owner. They were canceled in the queue before invoking the compiler. There is still no fresh native verification verdict for this repair.
