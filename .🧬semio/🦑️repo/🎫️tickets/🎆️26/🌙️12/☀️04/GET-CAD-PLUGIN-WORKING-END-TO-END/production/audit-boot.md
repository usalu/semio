# 🚦️ Audit: shortest route to a CAD playground in a browser (2026-12-24)

Scope: why the boot took 171 min, what it spent time on, why reuse was 37 %, what is cached, and the fastest way to see or test the CAD editor on this 16 GB Mac.

Labels: **read** = seen in a file or log; **calc** = my arithmetic on a log; **assumed** = not checked; **not run** = no command executed.

What I ran: read-only `grep`, `find`, `ls`, `ps`, and one Python script in the scratchpad (`/private/tmp/claude-501/s/558858879920/scratchpad/split.py`, `attr.py`). I ran no `repo`, `cargo`, `wasm`, bundle, test, `dev` or `run` command and changed no file outside this report. The two running boots were not touched.

## 1. The two runs

| Run | Log | Start to end | State at end |
|---|---|---|---|
| Yesterday, step set `serve` (phase 2 only) | `T/🗑️generated/boot-1223-184116.log` (42.4 MB, 326 `[native-build]` status lines) | 18:41:16 to 23:32:10, **171.7 min**, ended by `stopping on request` | 2 of 5 components staged, 2,549 units processed, 945 reused |
| Today, step set `serve` | `T/🗑️generated/boot-1224-042209.log` | started 04:22:20, still running at 04:27 | cold compile of the repo's own native dependencies (`binary-install`, `dialoguer`, `cargo_metadata` …), 119 `Compiling` lines, 15 status lines **read** |

Read: the boot script runs phase 2 only for `serve`; the component phase (`--facet model`) is skipped. Its `check` needs 28 GiB free and 5,400 MB available with normal pressure. `boot-until-served.sh` only repeats on memory shortage. `CARGO_BUILD_JOBS` is set from `JOBS` and defaults to **1** (`boot-cad-from-overlay.sh`, read). The log confirms: `CARGO_BUILD_JOBS limits the local jobserver to 1 of 5 compiler slots`.

Nobody has written why yesterday's run was stopped. The log only says `stopping on request` (assumed: a person or the coordinator).

## 2. Where the 171 min went

Two measures disagree, because they count different things. Both are shown.

**A. Broker status lines** (326 `[native-build]` lines, each with a wall-clock `min` value, `frozen` flag and running count; calc with `split.py`):

| State of the admission broker | Minutes | Share |
|---|---|---|
| `frozen` (memory admission frozen, the job waits for memory) | 79.6 | 46 % |
| not frozen, 0 units running | 68.6 | 40 % |
| at least one unit running (compile) | 20.0 | 12 % |
| of which a stage was also running | 3.5 | 2 % |

Attributed to the last seen activity (`attr.py`, coarse): frozen time is almost all in `resource-directory-admission` (67 min); idle time is `resource-directory-admission` (48 min), `artifact-capture` (16 min) and `cargo` (9 min).

**B. Cargo's own `Finished` lines** (read):

| Cargo pass | Wall time | Ended about (from `running for N min` ticks) |
|---|---|---|
| 1 | 11 m 48 s | ~19:05 |
| 2 | 46 s | ~19:06 |
| 3 | 43 m 03 s | ~20:02 |
| 4 | 33 m 19 s | ~20:35 |

Sum **89 min**, about half the run. The breakdown of pass 1 (`[phase]` lines, read): total 725 s; `provenance:observe` 110 s; `consume` 216 s, of which `cargo` 331 s (frontend 266 s, codegen 58 s, unsplit 4 s, critical path 19 s); 58 units compiled (172 s summed), 423 units restored from the local cache (25 s), 57 fleet lookups missed (3 s).

**How to read this.** The broker counts only the units it admits. A cargo pass can run inside a time the broker reports as `idle` or `frozen`, so buckets A and B overlap and cannot be added. The honest split is: about 90 min of cargo wall time (B), about 80 min frozen waiting for memory (A), and about 70 min of source admission, artifact capture and waiting on stage-level "still running" messages (A, coarse). Link and wasm-opt do not appear in the log (0 `Linking`, 0 `wasm-opt`). Transpile appears 3 times (`wasm2es6js` 3, `vite` 4). A transpile of `semio_hub_cad_component` was held back once (needs about 5,885 MB, host had 6,903 MB). It was computed locally, not shared with the fleet. The web engines (editor, surface, node graph, session) were not rebuilt in the log; they were restored from cache.

Memory waits are not large in absolute terms: four `command waited` admissions total 178 s (calc). The time goes into the `frozen` state, where the broker holds work until grants grow (seven `grant grew` messages per wasm-bindgen and framework unit, read). One unit peaked at 1,564 MB against a 1,536 MB library budget and was "not on the carving" (read, `[unit-cache]` line).

## 3. Why only 945 of 2,549 units were reused (37 %)

Read from the log: 945 reused = 739 local + 114 fleet. Within pass 1, 423 of 481 units were restored locally, so the reuse inside one pass was high. The low total comes from keys and eviction across passes. The causes below are from `T/build-tooling/report.md` (read, its numbers calculated from unit graphs, not measured on a boot):

1. **Per-pass folder in the key.** The four CAD passes run in nested workspaces. Crates outside the pass workspace are keyed by absolute path, which contains `.cache/w/<hash>`. Of 1,120 crates, 776 had more than one cache slot. Of 773 own misses in pass `784147bbc5`, 710 are explained by the source path alone. Patch `closed-folder-frame.patch` (**not run, not tested**) keys by content. Estimated sharing with the patch: passes 2 to 5 share 39, 679, 677, 677 of 679, 773, 679, 679 own crates. That is the reuse this boot needed.
2. **Pins void since 20:34.** Component builds ran under the label `g`, so their pin files never matched `l/<lane>`. Units finished earlier could be evicted between retries. Fix is live in the overlay since 23 Dec (read, report fix 2). Not verified by a build.
3. **Units lost at memory refusal.** On 21 Dec, `admission-tempfail` refused five units and the storage gate blocked the retry. The lane's compiled units had to be compiled again (read, `T/cad-end-to-end-2026-12-21.md`). Blocker `g1-m12-1082` (retry recompiles finished units) is open.
4. **Store eviction.** Store counts shared bytes twice (19,518 objects, 12.18 GB allocated, 11.86 GB private). `store-own-bytes.patch` changes what counts (not run).

## 4. What remains (from logs, assumed where marked)

- Yesterday: components 3 to 5 not staged (2 of 5 at stop). Phase 2 playground not started (`[dev] serving cad` never printed).
- Today: the run still compiles the repo's native dependencies; after that, staging and the playground stage. Whether `describe` must be rerun after the app channel bump is **assumed** not needed (the boot script says it is needed only after a bump; none is in the log).
- Component `aec-building-energy` has a finished wasm (see §5). The other four are **assumed** missing (only one component-models generation exists in `browser/prototype/component-models`).

## 5. Products that can be reused (read: name, size, date)

| Product | Path (under `CAD` or the cache root) | Size, date | Note |
|---|---|---|---|
| CAD component wasm, `aec-building-energy`, prototype, wasm32-wasip2 | `.cache/b/p/m/browser/prototype/component-models/a63c8470c9e058857e93d0c9/7defe7b00392f6f9b4f4e451/📦️component.wasm` | 63,709,141 bytes, 23 Dec 06:10 | receipt: sha256 `75f09329…`, `sourceTreeDigest 61d42cc0…`, rustc nightly 9f36de77. **Assumed** valid only if the current source digest matches; not checked |
| Web engine wasm packages | `.cache/b/p/m/c/d9ecc643…/browser/prototype/wasm-packages/` `901f7777…` (editor), `0eac234e…` (node graph), `b88deb63…` (session), `c31d3002…` (surface) | 23 Dec 15:26 to 20:37 | packages with `.wasm` and `.js` |
| Describe tool | `.cache/b/p/m/browser/prototype/tools/descriptor-emitter/darwin/semio-plugin-describe` | 15.8 MB, 23 Dec 00:45 | many copies under `.cache/b/p/m/ep/darwin/*` |
| Native transpile tool | `.cache/b/p/m/browser/prototype/tools/native-transpile/darwin/semio-native-transpile` | 36.3 MB, 20 Dec 17:49 | |
| CAD sessions and plugin list | `.cache/b/p/m/browser/prototype/sessions/cad/` | 68 KB and 44 KB, 21 Dec 07:45 | |
| Spatial session wasm (TS tests) | `CAD` repo `✏️s/🔨️modules/🌐️spatial-kernel/⚙️engine/🧠️semio/🌊️session/📦️packages/🦀️rust/🕸️bindings/semio_session_bg.wasm` | 5,019,931 bytes, 29 Nov 14:54 | **stale** against current source (the 21 Dec note says the same) |
| Old CAD bindings | `…/📐️cad/📦️packages/🦀️rust/🕸️bindings/cad_geometry_bg.wasm` | 5.3 MB, 29 Nov | stale |
| Old surface binding | `…/🗺️surface/📦️packages/🦀️rust/🕸️bindings/framework_surface_bg.wasm` | 5.1 MB, 30 Nov | stale |
| Overlay receipt | `~/.l/3f08/st-agent-581eb8/✏️s/🧑‍💻dev/🧩️catalog/🤖️generated/🧾️receipt.json` | 7.5 MB, 23 Dec 09:01 | |

Cache totals (read via `du`): `~/Library/Caches/semio` 5.8 GB, repo `.cache` 47 GB. `~/.l` did not finish within the time limit (not measured). No built native shell (wgpu) binary was found in `.cache` or `~/Library/Caches/semio` (`find` for executables over 1 MB, depth 8; not exhaustive).

Not found: a complete set of five component wasm files and a renderer bundle. So nothing in the cache can be started as a full playground without a new component build.

## 6. Faster ways to see or drive the CAD editor

- **`--serve-existing`** (`🎮️playground/🚀️serve-existing/🟦️.ts`, read). It refuses unless the catalog is current, the session is retained, all models are current, the renderer is published and the pair matches. Today the session exists (21 Dec), one of five models exists (23 Dec), and no renderer bundle was found. **Assumed refused** with `model-missing` (four components) and `renderer-missing`. Not run.
- **Storybook** (`.storybook/README.md`, read). Port 6010. `repo run repo-storybook:dev-storybook-ui` and `…-styling` need no unrelated WASM, so they show the editor chrome. OS, plugin and WASM stories need the real producer artifacts, so the geometry editor is not available there. Not run.
- **Hub routes and the native shell.** Not examined in depth. The wgpu shell folder `🧊️wgpu` in the playground has tooling and tests only; no shell binary was found (see §5). `semio-os-mcp` was not found at depth 6 in the repo. **Assumed** not a shortcut.
- **Vitest, CAD TypeScript suites**: they need only the spatial session wasm (5 MB, stale) and `node_modules/.bin/vitest` (both present, read). No component build is needed. The 21 Dec note records 508 passing tests (367 + 7 + 16 + 9 + 93 + 6 + 7 + 3, 0 failures) against the 29 Nov bindings. Not re-run.

## 7. Native tests without the wasm chain

Rust (no wasm needed). Commands from `T/build-tooling/report.md`, not run:

```
repo cargo --offload=never -- test -p semio-framework-repo-cargo-lanes
repo cargo --offload=never -- test -p semio-framework-repo-cargo-unit-hashes
repo cargo --offload=never -- test -p semio-framework-repo-cargo-growth
repo cargo --offload=never -- test -p semio-framework-repo-cargo-broker
repo cargo --offload=never -- test -p semio-framework-repo-cli broker_and_wrapper_must_be_ready_before_managed_cargo_can_start
```

Expected count: not known. The `#[test]` attribute counts in these crate folders (read, upper bound, not the cargo list): lanes 41, unit-hashes 58, growth 18, broker 52, cli 150 (the whole CLI crate). Confirm with `cargo test -- --list` once it runs.

TypeScript CAD suites (vitest, not `repo`), not run. From the repo root:

```
sh cad-vitest-native.sh "✏️s/🧑‍💻dev/📐️cad/🧪️tests/🎚️config/🟦️.ts" <file>
```

(`cad-vitest-run.sh <file> <name>` prints a summary.) Expected: the 508 tests of §6, if the file list matches the 21 Dec run. Rerun against a fresh `semio_session` build before trusting it. The fixture config `cad-vitest-missing-files.config.ts` stubs shared files that have not arrived.

## 8. Recommendations, ordered by minutes saved

Estimates are mine, not measured. The ranges are wide.

1. **Do not restart the boot from zero.** Yesterday's run lost 171 min to a stop at 2 of 5 components. The new run already holds finished units in the overlay and cache. Let it finish. (Saves about 170 min compared with a fresh boot. The run is active; I did not touch it.)
2. **Get reuse working between passes.** Apply and test `closed-folder-frame.patch` and keep the live pin fix. Expected cargo saving: most of passes 2 to 4 (about 40 to 70 min of the 89 min on a fresh boot). Needs a test run first (`repo test-file` on `🧭️remap/🧪️tests/🪞️closed-folder`), per the report.
3. **Raise compile parallelism when memory allows.** The default `JOBS=1` runs cargo on one core while the machine has 10 cores (read). Try `JOBS=3` when free memory stays above about 8 GB. Estimated 30 to 45 min saved on the cargo passes. Risk: more memory waits; watch the frozen share.
4. **Keep other heavy work off the machine during a boot.** Frozen time was 46 % of the wall time (read). Running services seen in the log: `fleet:test-file` (1.5 GB), `root:dev mcp stdio` (1.2 GB), `bun serve` (1 GB), the Claude Helper processes. Pausing the first two when free memory is low could remove up to about 60 min of frozen time. Not measured.
5. **Reuse the finished `aec-building-energy` component** if its source digest matches the current tree (receipt `61d42cc0…`). Saves one of five component builds. Check with the receipt before use.
6. **Keep the admission-tempfail loss from recurring.** Units compiled and then refused lose their cache entry; blocker `g1-m12-1082` stays open. A fix here saves the recompile of finished units on every retry.
7. **For tests now, skip the boot.** Run the Rust crate tests and the CAD vitest suites directly (§7). This costs minutes, not an hour, and needs no component build. It runs against the stale spatial wasm, so treat the TypeScript results as provisional.
8. **For seeing the editor now, do not use `--serve-existing` or Storybook.** Both need the missing components or renderer (§6). Wait for the running boot instead.

## 9. Open points

- Who stopped yesterday's run, and why (log says only `stopping on request`).
- Whether the phase-2 `serve` step builds the missing four components itself. The log of today's run is still in progress.
- Whether the `aec-building-energy` receipt matches the current source tree (not checked).
- Hub routes and any native shell binary: not examined in depth.
- Nothing here is verified by a run. The patches named in §3 are untested.
