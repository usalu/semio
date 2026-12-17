# BIM Build Dependency Evidence

The Hub lock traversal from `semio-hub-bim-component` resolves 1,393 package entries with 1,348 distinct package names. At 05:05 CET, 944 of those names had at least one retained WASI output in the ticket build directory. This is a cache inventory. A lock contains more edges than the active WASI build, and the presence of an output alone does not establish that the current compiler can reuse it.

The recorded build compiled five reachable packages with `tests` in their package names. Their parent manifests list them as regular dependencies. Some carry production code. The SVG facade, for example, reexports IO, example and editor modules from the package named `semio-s-artifact-stdio-svg-handcrafted-diff-codec-tests`. Moving that dependency to `dev-dependencies` would remove production symbols. A clean split needs to move runtime owners to their domain packages, keep pure fixtures in test packages, and verify the actual feature-resolved Wasm dependency graph.

This evidence supports treating the admitted feature graph and compiler outputs as immutable build inputs. The lockfile inventory is diagnostic and cannot give a reliable completion percentage for the current build.

At 05:38 CET, the same inventory restricted to BIM-owned names found some WASI output for 239 of 258 names. The main BIM artifact, Hub wrapper and final component were among the 19 without output. Several of the remaining entries are test-named packages. The current build was still running and had reported no new compiler error.

At 05:57 CET the repository dry run with `--source=snapshot --snapshot=last` rejected the BIM component target as a task that does not run on a reusable source snapshot. It did not start the target. A second dry run with only `--source=snapshot` produced no result in the available check interval and was cancelled. A working snapshot lane for the BIM target remains unverified.
