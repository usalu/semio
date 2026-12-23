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
