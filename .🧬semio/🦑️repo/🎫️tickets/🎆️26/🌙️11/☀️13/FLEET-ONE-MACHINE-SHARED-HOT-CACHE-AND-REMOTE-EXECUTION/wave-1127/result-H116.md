# Result H116 (11/28): observed-something law, source-grep tests, fewer test binaries

Nothing landed (only H101 lands). Stages: `S` = `/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H116/`.

| Stage | Content | Hand to H101 |
|---|---|---|
| `S/stage-H116` (239 files) | preload + schema + tests, 7 offender fixes, 1 source-grep conversion, generator `carriesTests`, 219 bim `[lib] test = false` | now (after `repo land check`, see Unverified) |
| `S/stage-H116b` (`bunfig.toml`) | arms the preload for every `bun test` | ONLY after the fleet census below is clean |

Kept scripts: `T/🧰️scripts/H116/` = `observed-census.ts` (static TS census), `observed-dynamic.py` (runs files under the preload, lists unobserved tests), `rust-census.py` (static Rust census), `bim-lib-test-false.py` (stages the 219 manifests).

## 1. Observed-something law

**Runner-level check (bun).** New member `🧰️framework/🔨️modules/🏃️process/🧪️testing/🟨️bun/👁️observed/` (`📜️script.ts` preload, `🟦️.ts`, `🧬️schema/🔣️.json` with the law and the shrinking exempt list, `🧪️tests/` with a language-agnostic corpus that runs a real `bun test` process). The preload installs `expect.hasAssertions()` before every test (bun's own Jest-compatible counter: independent oracle) and wraps `node:assert` and `node:assert/strict` (default, call, named and namespace imports) so each real assertion counts too. `SEMIO_TEST_OBSERVED=off` switches it off for one run; a misspelling never does. Exemptions only by file path with a reason; the list starts empty.
- Finding that shaped the design: bun's counter ignores `node:assert`; without the wrapper every `assert`-style file (derived-config, many `🧪️tests`) would be a false offender.
- Limit: bun prints its own English message `received 0 assertions, but expected at least one assertion to be called`; `process.on("exit")` does not fire in `bun test`, so no bilingual hint is possible; the schema description carries both languages.
- Rust (cargo): libtest has no hook. Honest answer: the runner-level check is static, `rust-census.py`: 16,297 tests in 3,133 files; 281 candidates without any assertion macro, but 277 delegate to helpers (`close`, `consistent`, `roundtrip`, `contract::verify`); only 4 bodies are truly empty (`libtest_probe_passes`, `libtest_probe_ignored` = runner probes; `every_pre_split_public_path_resolves` in `📡️replication/🧪️tests/🔬️facade`; `null_inspector_observes_nothing_observable` in `🔄️machine`: compile-only). 142 more tests only pass unless an `unwrap`/`?` fails. A runtime Rust counter needs a `semio_assert!` family and a custom harness: proposal, not staged.

**Offenders (static, TS under the library + process roots):** 1,969 bun test files, 11,685 tests. 47 tests without an `expect`/`assert` call + 7 that only call helpers, in 37 files (list at the end). Static overstates: most delegate to helpers that do assert (`matches`, `nativeHostContractLaws`). Truth needs a run:
- Ran the 21 lightest flagged files under the preload: **9 tests in 6 files really observed nothing** (with `node:assert` counted: 5 in 3 files).
  1. `⚡️caching/🕸️graph/🏁️startup/🚦️service/🧪️tests/👁️outputs/🧊️provider`: `infrastructure-failed-operation`, `bootstrap-failed-operation`, `service-failed-operation` (isolated-process tests: the parent made no assertion on the child result).
  2. `⚡️caching/…/🔌️nx/📦️outputs/👁️observation/🧪️tests`: `a settled delivery does not leave reentrant authority…` (only `await followup`, nothing checked).
  3. `build/🟦️typescript/🧩️units/🧪️tests`, plus 5 more files: a `test("cleanup", …)` that only removes temp dirs (it is a hook, not a test; counted as a passing test).
- The "one set that passed for months checking nothing" is class 1: every `registerIsolatedBuildTestV1` test (parent process spawns `bun test` and only throws on failure). Fixed at the root in `🧪️testing/📥️invocation/🟦️.ts`: the parent now asserts the child's exit status / admitted primary rejection.
- Not run (heavy, load 60-100): the other 21 flagged files (bazel, cargo, resident, sidecar, bootstrap, coordinator, containers, image, patches, native-build, lease). The loop-or-branch-only population (1,586 tests whose every `expect` sits inside a loop, `if`, `catch` or callback) passes silently when its corpus is empty; only the runtime check finds those. **Fleet census to run before landing `stage-H116b`:** `observed-dynamic.py <preload> out.json 120 < files` over the 1,969 test files, offload to idle workers; every file it lists is either fixed or exempted with a reason.

**Fixes staged (7 fixes in 9 files):** `registerIsolatedBuildTestV1` asserts child status (covers class 1); nx observation test asserts `followup` resolves; six `test("cleanup")` become `afterAll` (patches/loader, bundle-isolation, authorizers/bundle, sidecar stop-sender, `🧩️units`, slice-lab frozen).

## 2. Source-text tests

Static AST census (`observed-census.ts`): **216 files, 635 of 13,699 `expect`s** are text matchers (`toContain`/`toMatch`) on a value read from disk; **42 tests consist only of such assertions**. Top by tests: `🚏️admission` (4: orders of statements in the nx daemon service and `bootstrap/📜️script.ts`), `🏡️resident/🧪️tests/🚫️retired` (2), `os-dev-composition-ownership` (2), then 36 files with 1. Top by expects: `🎛️commands/…/🪞️parser-projection/🧩️split-leaves` 25/93, `🚏️admission` 23/66, `🥾️cross-platform-bootstrap` 17/126, `🧾️ledger/📐️model` 13/21, `🧬️mutation-family` 11/15.
Rust (`rust-census.py`): 38 `#[test]`s read a `.rs`/`.ts`/`.toml` file and assert `.contains(..)`: 23 in `💻️os`, 7 in `🐾️pets` (`the_module_calls_no_platform_transcendental`, one per pet module: a lint, not a test: belongs in a clippy/`disallowed_methods` gate), 6 in `🦑️repo`, 2 in `🖱️ui`.
**Converted (staged):** `🏗️build/🏡️resident/🧪️tests/🚫️retired`: the entry test imports `🟨️.mjs` and checks `Object.keys` of the real module; the `--service` test reads the parsed catalog (flags and operation flags) instead of grepping JSON/TS text; ran 3 pass, 16 expects.
**Recipe for the rest:** (a) wiring/order greps (`🚏️admission`) need the service lifecycle extracted into a function over injected ports that returns an event trace; the test drives it with fake ports and asserts the trace (product change in graph/startup: not staged, seal-sensitive); (b) "no X names Y" greps become an AST or import-graph law on shared fixtures (`🧪️tests/🧱️root-inference-law-source` already does this); (c) per-pet transcendental greps become one lint.

## 3. Fewer, larger test binaries (bim)

Workspace `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model` (standalone, 255 carved member crates, generated by `🏗️authoring/📦️crate-tree`). Facts (reaching every `#[path]`/`mod` file from each crate root):
- 255 members = 255 `cargo test` unit-test binaries (each links the crate's full dependency closure). **Only 36 carry any test (1,046 `#[test]`s); 219 binaries run zero tests.** No member declares `test = false`.
- The 36 are: 12 pure test crates (`tests`, `tests-2..5`, `*-tests`: they mount tests from all over the artifact, e.g. `tests-5` 76, `family-tests` 67, `incremental-tests` 81, `utilities-tests` 131) and 24 production carves with inline tests.
- Test crates are also optional `testkit` dependencies of production crates (`testkit = ["dep:…-tests-5"]`), so merging crates needs every referrer manifest and the lock rewritten at once.

**Pattern staged (generator + data, no per-crate hand work):**
1. `📝️render/🟦️.ts`: `ManifestSpec.carriesTests` (required); a crate that carries no test mount renders `test = false` under `[lib]`. Both call sites pass it (`crate.test !== null`; scaffold passes `true`). Corpus row added in `📝️render/🧪️tests/🔣️.json` (+ schema + `document.lib.test` assertion; third-party TOML parse already in that test).
2. Existing manifests: `bim-lib-test-false.py` sets `test = false` in the 219 members that reach no test (regenerating would produce the same).
3. Result: **255 → 36 test binaries (-86 %)** before any merging.
**Next step (designed, not staged):** one test crate per domain package, e.g. `inferences`: `incremental-tests`, `family-tests`, `tests-3`, `tests-4`, `tests-5` (317 tests) become one crate `…-inferences-tests` whose mirror is the union of the five nests (merge by module name; identical `#[path]` leaves dedupe; different leaves under one name abort), one `[dependencies]` union, referrers' `testkit` rows and the lock rewritten in the same landing. Goes into `🧮️pack` (group test mounts by domain package) so the generator keeps producing it. Needs a green build to verify; blocked here, see below.

**Measurement (before/after):** see the section at the end.

## Verification

- Preload laws: 8 pass, 0 fail (`bun test` in the stage tree; includes a spawned `bun test` for 4 corpora).
- Retired-contract conversion: 3 pass, 16 expects.
- The 6 fixed dynamic offenders were re-run under the preload before the fixes: 9 → 4 unobserved; the remaining 4 are exactly the fixed tests (the fixes themselves are staged, not live: not re-run live).

## Static zero-assertion list (37 files, `file:lines`)

```
⚡️caching/💾️storage/🔒️enforcement/📦️budget/🕸️graph/📏️headroom/🧪️tests/🟦️.ts:91
⚡️caching/💾️storage/🔒️enforcement/🔌️nx/📦️outputs/👁️observation/🧪️tests/🟦️.ts:73
⚡️caching/📥️inference/🧪️tests/🔍️imports/🟦️.ts:78
⚡️caching/📦️artifacts/🐳️containers/🧪️tests/🔁️lifecycle/🪝️automatic-hooks/🟦️.ts:4
⚡️caching/📦️artifacts/📝️derived-config/🧪️tests/📝️derived-config/🟦️.ts:59
⚡️caching/📦️artifacts/🔒️bounded/🧪️tests/🍎️image/🟦️.ts:80
⚡️caching/🕸️graph/🏁️startup/🚦️service/🧪️tests/👁️outputs/🧊️provider/🟦️.ts:71
⚡️caching/🕸️graph/🔏️seal/🎯️selection/🧪️tests/🟦️.ts:52,53
⚡️caching/🚀️bootstrap/📥️admission/💾️storage/🧪️tests/🟦️.ts:27
⚡️caching/🚀️bootstrap/📦️dependencies/🧾️incremental/🧪️tests/🟦️.ts:144,148
⚡️caching/🚀️bootstrap/🛠️tools/📦️sdk/🎟️capacity/🧪️tests/📤️derivative/🟦️.ts:64,65
⚡️caching/🧪️tests/📦️native-dependencies/🧪️tests/🟦️.ts:51,75
⚡️caching/🧪️tests/🛑️coordinator/🔮️oracle/🟦️.ts:5
⚡️caching/🧹️pruning/⏱️continuation/🧪️tests/🟦️.ts:14
🏃️process/🦀️cargo/🏃️execution/🧪️tests/🟦️.ts:29
🏃️process/🦀️cargo/🧪️testing/📦️executable/🧪️tests/🟦️.ts:21
🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/⏳️tools-grace/🧪️tests/🔄️handoff/🎞️fixture/🟦️.ts:11
🏗️build/🏡️resident/📜️journal/🧪️tests/🔒️lock/🟦️.ts:42
🏗️build/🏡️resident/🧪️tests/🔭️watch/🌐️hub/🟦️.ts:85
🏗️build/📏️incremental/🏎️bench/🧪️tests/🟦️.ts:137
🏗️build/📥️inputs/🎯️precision/🧪️tests/🔣️glob-dialects/🟦️.ts:56
🏗️build/🔧️tools/🏗️bazel/🧪️tests/🟦️.ts:85,154
🏗️build/🔧️tools/🏗️bazel/🧵️sessions/🧪️tests/🟦️.ts:610,625
🏗️build/🕸️graph/🕰️generations/🔌️load/🧪️tests/🟦️.ts:659
🏗️build/🧪️tests/🟦️.ts:52,54
📦️artifacts/🏗️native-build/🧪️tests/🟦️.ts:183,216
🔍️discovery/📋️policy/⏯️tool-run/🧪️tests/🟦️.ts:22,23,24,25
🔒️leases/🧭️order/🧪️tests/📥️processes/🟦️.ts:83
🕸️dependencies/🟦️typescript/🧪️tests/🟦️.ts:5
🗂️workspaces/🟦️bun/🧪️tests/🗜️packed/🟦️.ts:20
🧪️tests/⚙️native-source-ownership/🟦️.ts:39
🧪️tests/📦️package-asset-constants/🟦️.ts:47,54
🧪️tests/🔗️markdown-inline-references/🟦️.ts:283
🧪️tests/🔧️build-surfaces/🟦️.ts:102
🧪️tests/🔬️workspace-contract/🎨️artifact-path-projection/🔶️authored-draw-preflight-context/🟦️.ts:159
🧪️tests/🗝️transaction-fixture-key-exactness/🟦️.ts:41
🧪️tests/🚦️test-dispatch/🟦️.ts:106
```
