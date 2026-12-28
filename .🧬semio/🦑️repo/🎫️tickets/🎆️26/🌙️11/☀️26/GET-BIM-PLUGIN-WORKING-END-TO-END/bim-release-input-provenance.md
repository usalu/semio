# BIM release input provenance

The release for immutable source `sha256:8f566330a680…` exited 75 in `20261226T162324221Z-5597-8zte4i`. The scope reached 1,831 projects. The first-admitter trace attributed 837 to Puzzle. The Pages checkout had no release output to stage.

The retained target-half fact for `@semio-tech/framework-os-dev` and `build-bim-react-release` is `selected/persist/graph-persist/503dd7259da1…json` beneath the graph image. Among the 348 retained fact records inspected, it was the only dependency array naming `@semio-tech/puzzle-plugin`. The record listed 135 project dependencies and 9,017 input files. Its explicit target prerequisites omitted Puzzle. The separately inferred `generatedDependencies` contained `@semio-tech/puzzle-plugin:wasm`, and `dependencyInputs` requested both `default` and `production` from Puzzle.

The target’s `viteBundleSources` expands `{workspaceRoot}/✏️s/🧑‍💻dev/**/*` for every variant. Owner discovery seeds JavaScript and TypeScript matches as compile inputs. Its generated-output resolver adds the linked producer when a matched entry reaches that output. The fact’s own file list includes Puzzle fixtures, interactivity tooling, and the Puzzle editor WASM bridge. The release’s BIM contribution and explicit renderer prerequisites were already scoped correctly. The whole-variant input glob is a second route to Puzzle.

The release should use the selected variant’s configuration and browser entry as typed runtime roots, keep the genuine shared and selected freshness inputs, and avoid using unrelated variant matches as compile inputs or rebuild dependencies. The release cut must then be measured in the full admission walk again. A budget increase before tracing and removing the unrelated producer would hide the failure.
