# 🧩️ What is still missing for 9b, 9c and 10

## 7d

1. `../graph-without-nx/cacheable-outputs/cacheable-outputs.patch` live, in one step with 7d. Who: coordinator.
2. The Rust twin compiled and green: `sh check.sh test p7d repo-graph-producer`. It failed before the repair, as it should. Who: native-run, with the build slot.

## 13, plans from the native graph

1. Compiled and green: `sh check.sh test p13 repo-graph-generation-reader`, then `repo-library-build-graph` and `repo-cli`. Who: native-run, with the build slot.
2. One TypeScript seal and one native seal of the same tree, then `compare-graphs.py`. Who: coordinator, in a quiet window. Measured earlier: about 4.4 GB for the TypeScript seal.
3. Its `evidence.json` into the tree and the shown kinds into the schema value; steps in `native-plans.md`.

## State of 9b, 9c and 10 (23 Dec, afternoon)

All three apply on the live tree in the order 9b, 9c, 10 with `patch -p1 -N --verbose`: 866, 37 and 309 hunks (on top of `cacheable-outputs`, 7d, 12, 13 and 14), no offset, no fuzz, no failed hunk. 9b has 121 files, 9c 22, 10 23. None of them touches a `Cargo.toml`, `Cargo.lock`, or a file of `7d-crate-definitions.patch` or `12-platforms.patch`. Re-check before applying: `patch -p1 -N -f --verbose --dry-run` (each on top of the one before).

TypeScript tests on a copy with all three (only the files a test imports, one file at a time, below 500 MB): default-tool 3, requirements 2, operations 23, runtime 3, help-runtime 2, help-snapshot 4, backends 14, portable-cli 15, consent 5, supply 5, flag-contract 3, all pass. dependency-capacity 27 pass with patch 14 (before it: 17 pass, 3 fail). build-surface: 0 tests under `bun test`, not run. The surface file validates against its schema (ajv). No undefined name in the 14 changed source and test `.ts`/`.mjs` files. **Nothing of Rust is compiled.**

Changed in the refit of 9c and 10: the two rows of the MCP build surface; `run.ts` needs no change any more (live already passes the tool); `"default": true` sits beside the new `"reading": true`; the help texts say "the registry default (semio)" and the three derived files were written by their own writers; six rows of the shared operation-tool cases now expect `semio`; its Rust twin asks for `"nx"` where it asked for the default; `⌨️command/💾️cache/🟦️.ts` passes the selected tool to `buildOperationRequiresV1` (a caller that is new since the cut; the law of 10 found it).

`N` = this folder, `L` = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library`. Times are given only where something was measured.

## 9b: Nx leaves the root and product manifests

1. **The user's yes.** After 9b the first `repo tools setup nx` downloads about 222 packages (about 71 MiB unpacked on macOS arm64), and `.nx/installation` is a dangling link today. Done when: the user said yes and `repo tools setup nx` exits 0. Who: the user. Cost: that download; time not measured.
2. **The moment of going live.** The changed root lock makes the next ordinary command install. Done when: applied, and `repo dependencies sync --all` exits 0. Who: coordinator. Cost: about 1.5 GiB per dependency generation, so about 1.7 GiB free above the disk floor; downloads only what the machine cache lacks; time not measured.
3. **The product locks: confirmed by Bun on 23 Dec.** With 9b, all five and the root lock pass `bun install --frozen-lockfile --lockfile-only --ignore-scripts` in a scratch copy with the network blocked; a planted wrong dependency is refused. `🎓️teaching` passes only with `15-teaching-lock.patch`, which its live lock needs without 9b too.
4. **Types across imports are not checked** for the changed `.ts` files. Done when: a full type check of them shows no diagnostic that today's files do not have. Who: native-run. Cost: more than 500 MB (stopped at 499 to 530 MB); no download.
5. **One bundler test not run.** Done when: `bun test ./L/🏗️build/🧪️tests/🕸️graph/📐️portable-model/🟦️.ts -t "independent bundler"` passes. Who: native-run. Cost: more than 500 MB (`esbuild`).
6. **Nothing that needs a managed Nx ran**, nor the Python oracles, the sealed-supply test, the e2e tests; 33 changed test files were outside the before/after series. Done when: after items 1 and 2 they show no failure that they do not show without 9b. Who: native-run. Cost: not measured.
7. Small: `project.json` files and generators name `node_modules/nx/schemas/…` in `$schema`; the path is gone after the next install (editor help only). Done when: `grep -rl 'node_modules/nx/schemas' --include='📋️project.json' .` finds nothing. Who: coordinator.

## 9c: only `--tool=nx` or `tools setup nx` may fetch Nx

1. **Rust not compiled.** Done when, on the copy with 9b and 9c: `sh check.sh test p9c repo-mcp` is green, with `a_named_tool_reaches_the_child_as_its_flag` and `neutral_build_invocations`. Who: native-run. Cost: one compile round; no download.
2. **The build-surface scenarios did not run.** `L/../🔌️mcp/🧪️tests/🏗️build-surface/🟦️.ts` is a scenario adapter; `bun test` finds 0 tests. Done when: its scenarios pass in the repository's test runner (exact command not checked). Who: native-run.
3. **The real fetch was never tried.** Done when, on a machine without Nx set up: `SEMIO_REPO_DOWNLOADS=off repo --tool=nx run <target>` exits non-zero and names what is missing; `repo --tool=nx run <target>` announces each package before it fetches. Who: native-run for the refusal (no download); the user's yes for the fetch (as 9b item 1).
4. **No real MCP call with `tool: "nx"`; Linux and Windows not run.** Done when: the call's child has `--tool=nx` at the head of its command line. Who: native-run.

## 10: `semio` becomes the default, against the four conditions

| Condition | State |
| --- | --- |
| 1 comparison on real targets | **not met**: never run |
| 2 one entry decides | **met in the sources**: the registry entry; MCP and dashboard read it |
| 3 a refused request names the reason and never fetches Nx unasked | **partly**: TypeScript cases pass, Rust not compiled, no real run |
| 4 cost of first runs with an empty store, three targets | **not met**: never measured |

1. **Comparison (condition 1).** Done when: `python3 -I compare-routes.py <repository> <result folder> --run` shows for every sample equal plan, order, cache keys, outputs and exit code on both routes; possible before 10, since both routes are `semio`. Needs a sealed graph and an installed `repo` of the live tree. Whether its cases cover every executor and language was not checked. Who: native-run. Cost: not measured; stays above 13.5 GiB free.
2. **First-run cost (condition 4).** No script measures an empty store; it has to be written. Done when: time, peak memory and disk of the first run are recorded for three targets. Who: native-run. Cost: not measured.
3. **Rust not compiled (conditions 2 and 3).** Done when: `sh check.sh test p10 repo-cli repo-library-build-graph` is green on the copy with 9b, 9c, 10. Who: native-run. Cost: one compile round.
4. **Dashboard reuse test** (`🎛️dashboard/🧪️tests/♻️reuse/🟦️.ts`) calls `rustc`, not run. Done when: it passes. Who: native-run.
5. **No real run of an unnamed command (condition 3).** Done when, with a current install: `repo run <cached target>` reports `semio`; with `SEMIO_REPO_DOWNLOADS=off` on a fresh copy it either works or names what is missing, and nothing of `nx` is fetched. Who: native-run. Cost: not measured; no download in the refusing case.
6. **CI.** The manual input of `.github/workflows/build-system.yml` still defaults to `bazel`, and its head calls Bazel the default implementation. Done when: decided that this is the workflow's own choice, or changed. Who: coordinator.
7. **Three red dependency-capacity cases: repaired** by `14-install-output.patch`, which goes before 9b; `install-output.md`. Done when: live. Who: coordinator.
8. **Order.** 10 goes after 9b and 9c. Without 9b an unnamed command could still install Nx with the root install.
