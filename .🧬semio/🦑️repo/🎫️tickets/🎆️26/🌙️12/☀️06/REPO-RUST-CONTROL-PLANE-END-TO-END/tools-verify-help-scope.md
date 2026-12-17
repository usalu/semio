# Tools Verify Help Scope

`tools verify` now declares an empty local flag list in the shared operation catalogue. Its English and German help retain the optional tool operands, global options and examples. The help stops inheriting `--json`, `--cwd`, and `--light` from the parent tools operation. `tools list` retains `--json` and `tools exec` retains its existing options. The native and managed verifiers and their output formats were untouched. The published MCP verify tool already gave this subcommand an empty operation flag list.

The authored generators refreshed the full compact catalogue and the compact help catalogue in `20261217T075211886Z-26231-gormbx`. The neutral scoping corpus covers verify and both siblings. The checked-in snapshots changed only the two localized verify pages.

The focused Bun regression failed before the catalogue change in `20261217T075134333Z-25647-26jfxj` because `tools verify` inherited its parent’s flags. The current native generator produced and compiled the help pages in `20261217T075407155Z-27894-yini7w` under a 256 MB Repo reservation. The native output, separate Bun renderer, six scoped bilingual snapshots and both embedded catalogue projections agreed. The reusable `tools-verify-help-proof.py` links the generator with authenticated retained serde JSON metadata and library, then compiles only the generated help consumer. No full CLI link or installed activation ran.

The broader existing scoping test passed the new tools checks and then failed on the unrelated cache-status row in `20261217T075418536Z-28070-ipkzkz`. Its expectation omits the already-authored `--action-key` and `--task`. That fixture row and command are outside this change.

The follow-up synchronized the neutral `cache status` and `capacity status` rows with their already-published flags. The broader subcommand scoping test then passed all 263 assertions in `20261217T075647508Z-29876-riuyic`.
