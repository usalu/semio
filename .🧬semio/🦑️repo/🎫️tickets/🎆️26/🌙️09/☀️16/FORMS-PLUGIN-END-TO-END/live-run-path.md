# Path to a live forms editor (audit of 2026-12-23, read from source and disk, no step run)

Blocked today by: an empty plugin catalogue (`✏️s/🧑‍💻dev/🧩️catalog/🤖️generated/🔌️plugins.json` is `[]`), a forms descriptor at channel 25 while the host expects 27, and Rust code that has not been compiled since the change. The missing terrain module that blocked flow does not affect forms.

1. Rust green: the artifact workspace (`rust-loop.sh`), then `🌎️hub/🧩️compositions/📋️forms/🧩️component` and `✏️s/🔌️plugins/📋️forms/🏭️bridge`.
2. Describe: `repo run workspace:components -- describe forms --profile prototype`.
3. Catalogue: `repo ./📜️script.ts generate` in `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry`, then `check`. Flow regenerates the same files: agree with the flow session first.
4. Serve: `repo ./📜️script.ts dev playground forms react prototype`, port 6058.
5. Journeys: `lane-forms-journeys.md`; Play targets `test-e2e-forms`, `prepare-forms-e2e`, `serve-forms-e2e`, `test-matrix-forms`.

Hand-written places outside forms to check after kinds, commands or topics change:
- `🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🔎️search/🧪️tests/🔬️long/🦀️.rs:93,101` (which forms commands are published, and which need approval)
- `🧰️framework/🔨️modules/🎠️kernel/🧪️tests/🧫️fixtures` topic fixtures (`forms.questionKind`)
- `✏️s/🧑‍💻dev/🧩️catalog/🧪️tests/🧩️integration/🧫️fixtures/📋️forms/🔣️.json`
- `🏢️semio-tech/🎡️play/🧪️tests/🎭️acceptance` forms fixtures and `🧪️tests/🧮️matrix/📋️forms/🔣️.json`
Generated afterwards: schema catalogue and docs (`repo schema generate`, `repo schema docs`), plugin catalogue (step 3), Cargo.lock files.

## Static site for forms.semio-tech.com (24 December 2026)
- Bundle: `repo ./📜️script.ts build forms react <prototype|release>` in `🧑‍💻dev/🚚️distribution` (needs `SEMIO_PLUGIN_CATALOG`) builds one app; the Forms playground needs no engines. The pattern to follow is `♻️mit-bestand/🧺️demonstrator` (one host, `CNAME`, `.nojekyll`, component cores as `.wasm.gz.bin`, 404 instead of an SPA fallback, 1 GB limit of GitHub Pages).
- The catalogue `🎠️playgrounds.json` and `🔌️plugins.json` are `[]` because every descriptor is at channel 25 and the host at 27, so nothing bundles before `describe` and `generate`.
- `site-chain.sh forms-4 prototype` runs check, describe and generate in one go.
- The fleet refuses the check: it requires 6144 MB physical memory, the ready machines had 3.7 to 5.1 GB.
