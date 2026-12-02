# Hub stdio-pdf source boundary

## Cause
`semio-hub-stdio-pdf` (test target `committed_descriptor`, `🧪️tests/🛂️committed-descriptor/🦀️.rs`) compiled the committed descriptor JSON in via `include_str!`. Source admission mounts a file pulled in through `include_str!` as a crate source: 5287 B (test file) + 1844794 B (`🧩️component/🔣️.json`) = 1850081 B, over `CRATE_HARD_BUDGET` (262144 B, 32 files). The `.descriptor.semio` pack, pulled in through `include_bytes!`, was not counted.

## Fix
The test reads both committed files at runtime through a small `committed_file` helper (`CARGO_MANIFEST_DIR/../../🧩️component/<name>`); no `include_str!`/`include_bytes!` remains. Behaviour of the test is unchanged.

Siblings: no other `semio-hub-stdio-*` crate includes its descriptor (only `bim` includes small IFC fixtures; `pdf` was the only offender), so nothing else changed. Other large descriptors (`image` 1.9 MB, `office`, `cad`, `semio`) are not compiled in.

## Changed files
- `🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/📘️pdf/🧪️tests/🛂️committed-descriptor/🦀️.rs`

## Test result
Command: `repo cargo --store=shared --configuration=prototype -- test --manifest-path 🌎️hub/Cargo.toml -p semio-hub-stdio-pdf --test committed_descriptor` (log: `🗑️generated/hub-boundary-test.log`; an earlier run was cancelled by a monitor timeout during the cold compile, `hub-boundary-run1-cancelled.log`).

- Source admission now passes: the crate compiled (335 units) and the test executed ("finished in 0.58s"). The boundary refusal is gone.
- The test itself FAILS for a different, genuine reason: the committed descriptor is stale against the current assembly (`the committed stdio-pdf descriptor is stale`). Examples: `apps[*].actions/commands` gain `formatKind` entries (actions 34/35 removed, commands 14/15 added) and `panelTabs[0].label.*.de` changed from "Artefakt" to "Dokument". This comes from concurrent pdf editor work in this ticket and is the test doing its job.
- Not regenerated here: the pair is a shared concurrently-edited artifact; regenerate with `repo run workspace:components -- describe stdio-pdf --profile prototype` once the pdf app work settles, then re-run the test.
