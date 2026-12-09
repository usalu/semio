# Workspace port D: publish, components, release

## Result
`repo publish`, `repo components` and `repo release` are native Rust verbs, removed from the workspace registry, the entrypoint fixture's `workspaceCommands` (now `repo`, `dev`, `verify`) and the root TS loader. `PublishScript` is deleted.

## Crate
`📚️library/🎛️commands/🚀️release` (`semio-framework-repo-command-release`), reusing `Runner`, `RegistryRunner` and `Text` of the code-style crate.
- `publish <os-hub|os-mcp>`: fully native. Same slice map and refusals as the TS; runs `repo run <target>`. Nothing uploads or pushes.
- `components`: native validation (subcommand set, `iterate` argument parser, usage text) and the same `iterate` routing cases as the TS law (`🧪️tests/🔣️.json` is shared by both languages).
- `release`: native refusal of any argument (TS text), otherwise runs the target.
- `--dry-run` (new, native only): prints the plan in en or de and starts nothing.
- Progress line on stderr (en/de, no default), cancellation kills the child and exits 130, a failing tool exits 1.
- Dependencies stage: the TS registry gate (`repo dependencies ensure`) is replaced by running `repo dependencies ensure` when `node_modules` is missing.
- Vectors: `🧪️tests/🧫️fixtures/🔣️.json` (schema `🧬️schema/🔣️.json`), recorded from the TS with `workspace-port-d-release-oracle.ts` (bun, `runCmd` mocked); plans and dry-run rows are hand-derived.

## Wiring
Verbs in `workspace-command-verbs`, command tree (`🦀️.rs`, `root.json`), cancellation list in `🚀️run-and-projection`, root `Cargo.toml` members, verbs `Cargo.toml`, `📋️build-owners.json`. Registry rows and registry test fixture (patch indexes moved) updated; entrypoint fixture vectors `publish-native`, `components-native`, `release-native` added. Root `📋️project.json`: `publish` runs `repo publish`; `release` and `components` run the owner script `🚀️release/📜️script.ts` (a plain router, no registry gate). The native commands start those targets with `repo run workspace:components|workspace:release --output=stream`, so the declared `dependsOn` of `components` now run first. The `release` target must not call `repo release` (it would recurse). Language allowlist row for the release module lowered 3 to 2.

## TypeScript compiler
The registry reason ("reaches the TypeScript compiler") came from the build driver closure, not from this module. A static import crawl of the closure (about 3500 files) finds the `typescript` package imported only by `🌐️browser-bundle/🏗️materialization/🧬️jco-module-rewrites/🟦️.ts`, which parses and rewrites jco-transpiled JavaScript modules, plus one test.

## Gaps
- The build drivers (descriptor emission, Cargo component passes, warden retry, storage gates, native transpile, `wasm-opt`, module probes, jco rewriting; roughly 500k lines in the crawled closure) are NOT ported. `components` and `release` still start the TS owner (`ComponentsScript`, `ReleaseScript`) as a child through `repo run`; only dispatch, validation, plan, dry-run, progress and cancellation are native. The TS stays because the owner imports it.
- The TS has no dry-run for the owner; `--dry-run` exists in the native front only.
- `publish` has no version, changelog or tagging logic anywhere in the TS (it only maps a slice to a local packaging target); none was invented.
- Real runs of `components` and `release` were not performed (long, mutate the shared worktree). The birth retry `rootCommandRetriesFreshBuildV1` for `components describe` has no consumer on the native route.
- The publish usage text now says `repo publish` instead of the retired `repo ./📜️script.ts publish`.

## Verification
- `cargo test -p semio-framework-repo-command-release`: 9 passed (vectors recorded from the TS, shared iteration cases, dry-run renderings, exit-code mapping, en/de messages). A help test and `--help` handling in the crate were added by another agent.
- Smoke with a `repo` release binary of the default lane (`.cache/b/r/m/u/l/d/t/release/repo`) and `SEMIO_REPO_PROFILE=1`: `publish os-mcp --dry-run`, `release --dry-run` (de), `components iterate draw --dry-run` (en), `components describe raster --dry-run`, and the refusals (`publish nope`, `publish`, `release x`, `components iterate`, `components bogus` in de) all show no `door.runtime` line; refusals exit 1, plans exit 0.
- Only dry-run and plan modes ran. No real publish, push, tag, `components` or `release` build was started.
- My own `cargo build -p semio-framework-repo-cli --bin repo` was killed with exit 143 several times (cause unknown), so the binary above was built by someone else after my sources landed. The cli entrypoint and verbs test suites were NOT run.

## Changed files
Under `🧰️framework/🛍️products/🦑️repo/🔨️modules/`:
- `📚️library/🎛️commands/🚀️release/`: `🦀️.rs`, `📦️packages/🦀️rust/Cargo.toml`, `🧪️tests/🦀️.rs`, `🧪️tests/🧫️fixtures/🔣️.json`, `🧬️schema/🔣️.json`, `🟦️.ts`, `📜️script.ts`, `🧪️tests/🟦️.test.ts`
- `📚️library/🎛️commands/🗂️registry/🔣️.json` and `🧪️tests/🔣️.json`
- `📚️library/📦️packages/🟦️typescript/📇️inventory/🎛️commands/🚀️release/🟦️.ts`
- `📚️library/⚖️laws/🗣️language-catalogs/🔒️allowlist/🔣️.json`
- `⌨️cli/🧫️fixtures/🚪️entrypoint/🔣️.json`
- `⌨️cli/🧭️repo-cli/`: `🚦️verbs/📦️packages/🦀️rust/Cargo.toml`, `🚦️verbs/🗂️workspace-command-verbs/🦀️.rs`, `🌳️command-tree/🦀️.rs`, `🌳️command-tree/root.json`, `🚀️run-and-projection/🦀️.rs`
Root: `Cargo.toml`, `Cargo.lock`, `📋️build-owners.json`, `📜️script.ts`, `📋️project.json`.
Ticket: `workspace-port-d.md`, `workspace-port-d-release-oracle.ts`, `workspace-port-d-prose-count.ts`.
