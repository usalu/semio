# 🐢️ What serialises the component pass (measured on the living pass, 18:52–18:56)

- Cargo runs with `CARGO_BUILD_JOBS=1`, jobserver `-j1`, `SEMIO_COMPILER_PARALLELISM=1`; one direct child of cargo in 217 of 217 samples.
- Log: `[compile-units] component build: 1 of 10 cores planned (… the memory the machine admission reserved carries only this many rustc units at the worst case of the largest ones)`.
- Innermost process under cargo (201 samples): `rustc` 60 %, the `bun` unit-cache wrapper 36 %. About 2.9 s of slot per unit, 21 units a minute.
- Wrappers sit in condition waits with a socket to the fleet host (`:6094`); no NFS file open. The journal lock was not separated from the network wait.
- Planning: `cargoUnitsFittingV1` adds the largest peak class (`semio-framework` 2150 MB, `semio-framework-kernel` 1450 MB) and then 1088 MB per further unit. 2048 MB (grown 2867, planned once at the start) gives 1.

## Next stage, existing option only
`repo capacity run --memory=3328 --cpu=3 -- repo ./📜️script.ts dev playground …` gives 2 jobs, `--memory=4352` gives 3. `--jobs`, `SEMIO_COMPILER_PARALLELISM` and `CARGO_BUILD_JOBS` cannot raise the count of a `--memory` run (the latter two only cap it). No option to defer store writes was found.
