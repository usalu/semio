# Retained build space at 20:51

The dedicated compiler volume had 5451 MiB available at 20:51:15 and 5371 MiB at 20:52:20 while pinned wasm-bindgen-cli installation was compiling. The prior 5038 MiB admission requirement therefore had 333 MiB margin at the latter observation, subject to further writes.

The install process had explicit persistent `CARGO_TARGET_DIR` in `m/t/p` and `CARGO_BUILD_BUILD_DIR` in `m/b/p`; `TMPDIR` was `m/cargo/prototype/tmp`. Therefore automatic disposal of a Cargo temporary target cannot be assumed to recover the installed build outputs. The published executable is verified against the version pin.

The managed component retry’s `lane.recoverStorage` evicts only same-filesystem idle lanes and explicitly excludes its requested lane; it measures headroom after each eviction. This protects the retained lane but does not expand the fixed compiler image or guarantee enough eligible bytes. No exact safe cleanup or additional managed growth command was proved, and no mutation was attempted. Evidence: `20261220T205115847Z-2165-9zuzlt`, `20261220T205148620Z-4249-sw8vwq`, `20261220T205207606Z-5301-0z3yy2`, `20261220T205220076Z-5947-d45tit`.
