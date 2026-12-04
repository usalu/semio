ready to land: /Users/ueli/semio-wave-sp/1204/UC1/stage

# UC1: unit-cache test reds (stage UC1, queued after LP1b)

Reproduced on a land overlay of live (nice 15, plain bun). All 30 tests of `🗃️unit-cache/🧪️tests/🟦️.ts` now pass with the stage (30 pass, 0 fail, 199 s at load ~45-60). No queued stage touches the two files (checked every queue tree); BC1b and TO2e do not fix these.

Root causes (all test faults, no product fault found):
1. Cargo ran in the scratch workspace (outside the repo `rust-toolchain.toml`) on the default `stable` toolchain, which has no cargo component here, so every `session()` test failed ("cargo ... not applicable to stable"). Fix: `process.env.RUSTUP_TOOLCHAIN??=pinnedToolchain` before any spawn (the pin was already read for the scheduler test; moved up).
2. "mac compiled once: 3 vs 1", focused lane, launcher chain: the scratch manifest had no `trim-paths`. Without `--remap-path-scope` the wrapper's `rustSourceRemapArgumentsV1` guard (`sourceRemapped`, script.ts) does not run, so the proc-macro dylib embeds `~/.rustup/.../lib/rustlib/src/rust/library/...` (rust-src component installed; verified with `strings` and with a manual rustc compile with and without the remap). The leak check then scopes the key to all roots, which include the lane, so each lane gets its own key. Fix: scratch manifest carries `cargo-features = ["trim-paths"]` and `trim-paths = "object"` (as the repo build does). Possible follow-up for an owner: a build without trim-paths on a machine with rust-src never shares proc-macro units (design guard from 11-22, not changed here).
3. "cached artifacts carry the file names of a plain Cargo build": since the canonical extra-filename (12-02) every unit also keeps its canonical-suffix original (hard link) beside Cargo's name. Test now asserts the plain names are present and that each extra file is the byte-identical canonical twin of a plain-named file.
4. "one Cargo process owns a lane": `AbortSignal.timeout(300)` passed inline made the 33rd acquire hang forever (reproduced standalone: hangs inline, rejects after 301 ms with a held signal), blocking the whole file and every later test. Test uses an AbortController plus a ref'd timer.
5. "waiters of a full slot pool use almost no CPU" (2.2% vs 2%): the window included module load/JIT of 12 simultaneous workers. Worker now starts the CPU window at the half of the wait (steady state); the 2% bound is unchanged and still catches polling.
6. Launcher block and the two jobserver stand-in tests: default 5 s bun timeout while sealing + booting `📜️script.ts` takes 7+ s under load (the child boot has its own 60 s limit; bun killed the child at 5 s, giving an empty stderr / "does not load"). Timeouts set to 120 s.

Files: `🧪️tests/🟦️.ts`, `🧪️tests/📥️worker/🟦️.ts` (both under `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/`). Bases fresh against live at 12:5x (live sha equal to the overlay base).

Proof: full file 30 pass / 0 fail; stage-restricted tsc over both files (no importers; test files): no error in them (4 lines of errors, all in untouched `📐️elastic/🚦️headroom/🟦️.ts`). Overlay `boot-UC1` and scratch deleted; no process left.
