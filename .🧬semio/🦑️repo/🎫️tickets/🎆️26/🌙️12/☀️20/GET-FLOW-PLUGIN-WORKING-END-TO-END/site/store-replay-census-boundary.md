# Store replay census source boundary

The failed WASIP2 driver admitted 266,061 bytes across 12 Store-engine source files, above the 262,144-byte owner limit. The earlier capture of the close/drop/pair file matches its live 13,420 bytes, SHA-256 `fc8a935d82354650f5af1b11fad844f13c485da94fe02c168e638060c00931b1`. Splitting that file within the same crate cannot reduce the aggregate.

The independent replay-census owner (5,320 bytes) uses derived replay and decoding state, not the concrete Store facade. It now resides in the existing derived-replay dependency. Engine forwards the existing feature and reexports the same public module path. The before/after functions are public at the cross-crate instrumentation boundary; their logic is unchanged. No limit or runtime dependency changed.

The actual source reader independently reproduced 266,061 bytes/12 files and measured the edited engine at 260,745 bytes/11 files in all four feature combinations. Derived-replay measured 107,621 bytes/7 with census and 102,315/6 without. Runs `20261227T073344150Z-86286-x3w03o`, `20261227T073927176Z-1457-zg9vd0`, `20261227T073927176Z-1458-dslnp3`. Cargo metadata accepted the workspace and feature wiring (`20261227T073923558Z-1238-ie22h6`). These checks do not prove Rust type checking or enabled-feature execution; the real component rebuild is in progress. No separate compiler was launched.
