# Norm visual retirement accounting, current-source verification

The representative test is `diagrams2d::tests::large_marker_table_renders_the_requested_rows` in `semio-s-plugin-norm-app-surface-visual-chrome`. The old full root workspace failed this case alongside other retirement-accounting failures. Its saved binary reproduced the assertion with 91 allocation bytes and a `[DEBUG] close_source clock` print under Rust output capture. The prior current-source run (`codex-norm-retirement-current.log`) was cancelled before tests and provides no verdict.

Submitted one exact filtered case at normal priority with `repo cargo --store=shared --configuration=prototype --parallelism=1 -- test --locked -p semio-s-plugin-norm-app-surface-visual-chrome --lib diagrams2d::tests::large_marker_table_renders_the_requested_rows -- --exact`. It uses normal dependency acquisition. Output: `🗑️generated/codex-retirement-visual-current-dec1.log`. No test verdict yet.

The run captured source snapshot `sha256:1c084b8ab4b8` and was admitted to source processing. A terminal result is pending.
