# Focused native verification topology

The supported shared-target ingress is `repo cargo --store=shared --configuration=prototype --parallelism=1 -- ...` (see `repo cargo --help`). It admits the operation normally, uses the shared store and avoids a fresh lane. The following are prospective commands; none was run here. On this host set the same language, self-reinstall and machine-state variables used by the existing queue before invoking them. A checkout can move while a run waits, so record the actual source identity/receipt and do not claim a held byte-for-byte source cut from the command alone.

## Page view production crate

The production crate `semio-s-artifact-stdio-pdf-page-editor-view` has `[lib] path="../../🦀️.rs"`, pointing to the actual live page `🔭️view/🦀️.rs`, which mounts search, compare and accessibility; compare mounts `🧮️diff`, accessibility mounts `🏷️structure`. Its direct manifest dependencies are semio-plugin, page-coordinates, PDF snapshot-2, UI contract, UI locale and serde_json. It is not the page test harness or a detached approximation.

```sh
repo cargo --store=shared --configuration=prototype --parallelism=1 -- check --manifest-path '✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/Cargo.toml' -p semio-s-artifact-stdio-pdf-page-editor-view --lib
```

This checks the three named mounted view modules and their actual dependencies, not downstream index, panels, transient work, object edits, page test behavior, or release. The graph is narrower by declared direct dependencies than the full page editor, which also directly depends on authoring, base, paint, redaction, edits, interaction, panels, fonts and other crates. This structural difference is not a measured memory comparison.

The other direct owners are `semio-s-artifact-stdio-pdf-page-editor-interaction` (its package root mounts page index), `semio-s-artifact-stdio-pdf-page-editor-edits` (its object-edits root mounts text-edits), `semio-s-artifact-stdio-pdf-page-editor-panels`, and `semio-s-artifact-stdio-pdf-view-lane` (its package root mounts transient work). Substitute each package name in the command above to check its production closure. Panels and edits depend on view and many other page crates; their peak need is not established by the smaller view manifest.

PNG modules `png-filters-and-samples` and `png-encoding-core` are mounted by the `semio-framework-pixels` library, not independent packages:

```sh
repo cargo --store=shared --configuration=prototype --parallelism=1 -- check --manifest-path '🧰️framework/Cargo.toml' -p semio-framework-pixels --lib
```

A successful check compiles/type-checks the selected production graph; it does not execute tests. The registered full page unit route selects `semio-s-artifact-stdio-pdf-page-editor-tests --lib` and its dev-dependency graph, including testkit/oracles, so it remains separately necessary for the behavior suite. The [Fleet route audit](FLEET-TEST-FILE-ROUTE-1152.md) describes the test-file and exact-source receipt limits.

The existing broad native PID 54967's observed request was 5673 MiB (807 fixed + 4866 unit peak), versus its 1664 MiB floor. No per-package dry-run forecast or measured admitted peak was obtained for the proposed selections; `--parallelism=1` constrains concurrency but does not reduce a single compiler unit's peak or guarantee the broker grants less. Shared artifacts can reduce real compilation only when their identity/profile is reusable. Do not equate a smaller declared graph or an old cache hit with lower admission, a successful compile, or completed tests. No build, promotion, GC, remote execution or process control was performed.
