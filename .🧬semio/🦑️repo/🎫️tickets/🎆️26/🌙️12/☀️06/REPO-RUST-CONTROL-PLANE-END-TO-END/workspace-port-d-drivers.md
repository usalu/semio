# Workspace port D: build drivers (components, release)

## Outcome
NOT ported. No Rust, TS, config or fixture file was changed, and nothing was deleted. Deleting the TS drivers without a working replacement would leave `repo components` and `repo release` unable to build anything, so I stopped after measuring the real scope.

## Why
`ComponentsScript` and `ReleaseScript` (`🚀️release/🟦️.ts`) are thin. The real drivers are `describeComponentsV1`, `buildReleasePipelineV1` (`🔌️plugin/🏗️build/🧩️driver-stages/🟦️.ts`, 417 dense lines, 64 KB), `iterateComponentV1`, and `profileIndependenceV1`. They sit on the Cargo component pass, warden retry, storage gates, descriptor emitter, native transpile, wasm-opt, module probes and jco rewriting.

Static import crawl, `workspace-port-d-drivers-closure.mjs`; relative `from`, `import()` and bare `import` edges, `.ts` and `.mjs` only, tests excluded:
- All four drivers plus the release script: 2417 files, about 265k lines.
- `driver-stages` alone including tests and JSON: 3535 files, 511k lines.
- Biggest sub-trees of the 2417-file set: `🦑️repo/🔨️modules` 1376 files and 160k lines, `🏃️process/📦️artifacts` 214 files and 20k lines, `🏃️process/🏗️build` 67 files and 10k lines, `💻️os/🔨️modules` 91 files and 9k lines.

The crawl over-approximates, because barrels and dynamic imports pull in unrelated modules. Even a 10x over-count leaves tens of thousands of lines of behaviour (cargo orchestration, storage reservation, warden retry, `wasm-opt`, jco rewriting) that must match byte for byte. A faithful port, an oracle per stage, and the importer cleanup do not fit one session.
There is also no TS dry-run for the owner drivers, so a byte-identical plan or dry-run oracle has no TS reference to compare against. The only existing plan and dry-run output is the native front from the earlier port (`workspace-port-d.md`).

## Verified (read-only smokes)
Binary `.cache/b/r/m/u/l/d/t/release/repo`, `SEMIO_REPO_PROFILE=1`. Each row is exit code and `door.runtime` line count:
- `components --help`: 0, 0
- `release --help`: 0, 0
- `components iterate draw --dry-run`: 0, 0
- `release --dry-run`: 0, 0
- `components describe raster --dry-run`: 0, 0

The plan prints `repo run workspace:components --output=stream -- describe raster`. The real run still starts the TS owner under Bun through `repo run`. I did not run `ps` during a real run, because none was allowed or started. The `repo` on PATH (`~/.local/bin/repo`) exits 1 on all four commands, so it is a stale binary.
Not run: `repo cargo -- test -p semio-framework-repo-command-release`. Nothing changed, so there was nothing new to test.

## Files
- Created: `workspace-port-d-drivers-closure.mjs` (closure counter, Node, read-only) and this report, both in the ticket folder.
- Changed or deleted: none. The temporary `🗑️generated/closure.txt` was removed.

## Suggested decomposition (each stage needs its own vectors and TS oracle)
1. Descriptor emitter and `describe` stage (`🖨️describe/🛠️emitter`).
2. Component pass: Cargo orchestration, jobserver, warden retry, storage gates (`🏃️process/📦️artifacts/🏗️native-build`).
3. Native transpile and jco rewrites (`🌐️browser-bundle`).
4. `wasm-opt`, module probes, publication.
5. `profile-independence` comparison.
6. `iterate` snapshot plans (`📸️plan`).
7. Then switch the `components` and `release` targets in `📋️project.json` to the native entry, and delete the TS drivers and importers.

## Gaps
All of it: both build drivers still run as TS under Bun, as listed in `workspace-port-d.md`. The `cargo` test suites of the cli entrypoint and verbs crates are still not run.
