# Native Command Registration

The installed `repo` binary panics while constructing the native command tree, before `examples list norms` runs. The backtrace identifies `registered` through `child_command` and `root`. The authored tree requests `replica relocate`, but the catalogue placed `relocate` under `schema` instead of `replica`. Moved the existing localized catalogue row to the correct parent and added a regression assertion to the existing command-tree tests.

The catalogue passes its JSON schema using Ajv, and all 66 literal `child_command` registrations in the authored Rust source resolve after the correction. `repo test-file` did not finish and was cancelled; `bun` was unavailable on PATH. The installed binary still requires rebuilding before its runtime behavior and the native-help suite can be verified.

The focused suite subsequently passed through `repo tools exec --light bun -- test`: two passes and six native-binary-dependent skips. The ongoing `repo-mcp:install` belongs to the fleet sidecar's ready supervisor. Its install target depends on an uncached native build; the build log describes a graph snapshot followed by tasks on the working tree, while release publication verifies a frozen source cut. Whether the resulting binary includes the catalogue edit must be verified after installation. The build was still in Cargo planning when inspected.
