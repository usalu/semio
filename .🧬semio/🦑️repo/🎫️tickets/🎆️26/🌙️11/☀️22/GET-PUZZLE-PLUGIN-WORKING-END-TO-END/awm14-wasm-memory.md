# Puzzle browser build: why `puzzle-plugin:wasm:prototype` reached 10 GB, and the fix (14 December)

## Finding (measured, `awm14-peak.py`, RSS plus swap of the process tree, on the 167 MiB core `🗑️generated/core13`)

| step | peak |
| --- | --- |
| stock wasm-bindgen 0.2.129 | 8515 to 9195 MB resident (+ up to 2 GB swapped), 17 to 30 s |
| the same with `--remove-name-section --remove-producers-section` | 9195 MB (no gain) |
| the same with `RAYON_NUM_THREADS=1` | 9130 MB (no gain) |
| reduced-memory wasm-bindgen (walrus patch below) | 6538 MB, with `MALLOC_ARENA_MAX=1 RAYON_NUM_THREADS=1` 6355 MB; the generator built by the new pipeline: 6392 MB |

- The 126 min run: rustc compiled the core in 122 min and finished, wasm-pack then ran wasm-bindgen as a child of the `bun script.ts wasm` driver. The warden counts the whole tree against the grant of the task (6900 MB): stock wasm-bindgen (about 9.1 GB) plus the driver (about 0.9 GB) gave the 10027 MB it reported. Two more runs of the same script (pids 2849011, 3189458) were cancelled the same minute at 9442 and 9287 MB, so three agents were in this step at once.
- Peak is in the parse of the core (RSS jumps from 1 to 6 GB between second 2 and 4), not in emit. It is walrus: for every instruction it records an offset map entry (`instruction_mapping`) even without DWARF, and keeps the capacity slack of every instruction vector. Together 2.6 GB. Core size is not the lever: the names were already hashed (22.6 MB), debuginfo 2.4 MB, wasm-opt does not run.
- The declared forecast of 6854 MB (512 + 38 x 167) was right only for a generator that no stock install provides. No stock generator can fit the 16 GB class (holdable 9012 MB) with this core, so the fix has to change the generator, not only the grant.

## Fix

1. `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🕸️wasm-bindgen/🩹️reduced-memory/` (new): the two walrus replacements as data (`🔣️.json`), the functions that stage the locked generator and the patched walrus sources from the Cargo registry, edit the lock (walrus from a path, every other pin kept), add an empty `[workspace]` and the path patch, and a stamp file `wasm-bindgen.reduced-memory` beside the generator (version, walrus version, digest of the patch).
2. Dependency preparation (`⚡️caching/🚀️bootstrap/📦️dependencies/🏗️native/🟦️.ts`): after `cargo install wasm-bindgen-cli --locked --force` it builds the staged generator with `cargo build --release --locked --offline` (43 s measured) and installs it over the stock binary with the stamp. The generator counts as ready only with the stamp of the current patch, so an unpatched install is rebuilt and a changed patch rebuilds. An explicit `SEMIO_TOOL_WASM_BINDGEN` is still taken as given.
3. Admission: wasm-bindgen factor 38 per MiB (6854 MB cold for this core, measured 6392 to 6538 MB, so the grant is above the peak), 16g class `postLinkMegabytes` 6900, `osReserveMegabytes` 7372, demand law `reserve + graph plan + max(final + library, postLink)` (7372 + 2048 + 6900 = 16320 of 16384 MB). These were first made earlier today (`abm14-build-memory.md`) and were found reset at 18:29 by a replica apply of another agent; applied again.

## Tests (fixtures)

- `🩹️reduced-memory/🧪️tests/🟦️.ts` with corpus `🔣️.json` and an independent standard-library Python oracle `🐍️.py`: source replacement (and refusal of a drifted source), lock edit, manifest patch, stamp (stale and missing stamp are not ready). 4 pass (`bun test`).
- The existing post-link, worker-class, unit-ceiling tests read the same numbers (38, 6900, 7372).

## Deterministic grant and one heavy post-link tool at a time (coordinator request)

- Class `16g`: new `driverMegabytes` 1024 (the driver tree that holds the grant beside the tool, measured about 900 MB), `postLinkMegabytes` 7800 (measured 6538 MB peak plus margin for a larger core). Demand law `reserve + max(graph + final + library, postLink + driver)` = 7372 + max(7680, 8824) = 16196 of 16384 MB; the class fits only when `postLink + driver` is within the holdable 9012 MB. Cold wasm-bindgen grant of the 167 MiB core stays 6854 MB, the nested grant is tool plus driver.
- Why three ran at once: every build has its own broker, and the host growth gate only looks at the free memory at the moment of asking, so three builds each got a grant. New post-link policy field `exclusiveFromMegabytes` 4096: the broker (`postLinkExclusive` option, wired in `🏗️artifact/🟦️.ts`) takes the machine-wide exclusive lease `post-link-exclusive` before a post-link tool whose grant is at least that size is admitted and releases it when the tool's connection ends. Two such tools never run at the same time on one machine, whatever number of builds ask.
- Tests: post-link 8 pass (new: the second heavy tool is not admitted while the first holds the lease, then is admitted after it ends; class demand, driver, budget 7800; corpus cap case 8 178 892 800 bytes), unit-ceiling 15 pass, worker-class 6 pass.

## Other edits made to get the run going (not part of the fix)

- Carving list of the ceiling schema: the 10 `wasm32-unknown-unknown` library units above 1536 MB (listed in `abm14-build-memory.md`, follow-up 2) were found missing after the 18:29 replica apply; declared again (`🧢️unit-ceiling` 15 pass).
- Merge leftovers of the same apply, removed so the repo could promote: duplicate `semio-plugin-tests-05-4` line in `tests-13/…/Cargo.toml`, old duplicate `ownershipWalkCheckpointedV1` (`🕓️walk/🟦️.ts`) and old `remoteCacheRecycleDueV1` (`🧠️memory/🟦️.ts`); the newer const definitions stay.

## State of the proof run (NOT green yet)

- `repo run @semio-tech/puzzle-plugin:wasm --language=en` (`🗑️generated/awm14-wasm.log`) did not reach the build step: it stopped with "The lock file of dependency scope ✏️s is out of date" (a peer's package.json edits in `spatial-kernel/…/semio/🌊️session` without the lock). Before that: sealed implementation blocked by merge leftovers (fixed above), graph read 35 min on a busy host.
- The generator is already installed in the cargo home (`.cache/b/r/m/cargo/home/bin/wasm-bindgen` plus stamp `wasm-bindgen.reduced-memory`), built by the new pipeline code, so the run goes straight to the cached compile and the 6.4 GB bindgen step.
- Not measured: the driver overhead beside the 6854 MB estimate (about 0.9 GB seen in the 10027 MB report) against the 6900 MB grant; expected 6.4 + 0.9 = 7.3 GB, i.e. 0.4 GB over the grant but with the peak the warden only cancels under swap pressure. If the proof run shows the task above its grant, raise `postLinkMegabytes` to about 7800 and the demand law to `reserve + max(graph + final + library, postLink + driver)`.

## Retries of the proof run (after the deterministic grant change)

Three retries (19:55, 20:26, 20:49, 21:15; about 25 min of graph reading each) all stopped at the same check: "The lock file of dependency scope ✏️s is out of date" (since the 20:49 run also scope 🌎️hub): `spatial-kernel/…/semio/🌊️session` no longer declares `@semio-tech/s-spatial-kernel-semio-session`, which the bun locks still list. Log of the last try: `🗑️generated/awm14-wasm.log`. The build step itself was not reached; the exit-0 proof is open until the sync agent refreshes the ✏️s and 🌎️hub locks.
