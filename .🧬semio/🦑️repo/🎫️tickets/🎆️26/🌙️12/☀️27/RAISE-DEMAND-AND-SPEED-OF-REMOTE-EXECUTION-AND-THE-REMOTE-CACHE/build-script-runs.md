# 🏗️ Why build-script runs nearly always miss

Measured 2026-12-27 on one Mac, read only, in `.cache/b/r/m/u` (lookups 13:12 to 16:31, stored runs of 1.5 days). Paths below are relative to `…/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache`.

## Numbers
- 87 lookups of `build-script-run:*`: 85 misses, 2 fleet hits. All 87 had different identities.
- 9 repeats differed in exactly two key parts: `env:RUSTC_WRAPPER` and `source`.
  - 3 had no stored earlier run (not cached; `semio-framework-repo-mcp` failed both times).
  - 5 had different executable bytes (another build of a dependency: `serde_core` below `serde_json`, `cc` with and without `parallel`).
  - 1 had identical bytes (`semio-framework-repo-launcher-workspaces`).
- 48 of the 85 misses had an earlier run with identical content and identical executable. 46 of them lie on both sides of 10:51.
- 273 stored runs, 72 of them copies of another one (same content, same compile key, other run key).
- Time of the 85 misses: median 2.6 s, 431 s in all (83 measured, waiting for slots included).

## Mechanism
- `source` of a run is `run:unit:<identity>` (`🏗️buildscript/🔑️run-key/🟦️.ts:12`, `:30`; used in `🏗️buildscript/🟦️.ts:90`).
- identity = sha256(["build-script-identity", portable key of the COMPILE of the script, sensitive paths]) (`run-key/🟦️.ts:21`, written from `📜️core.ts:311`).
- So `source` changes whenever the compile key changes, even if the executable does not. The compile key holds the bytes of the dependencies and the output contract version (`🔏️key/🟦️.ts:260-261`).
- `sensitive` is not the usual cause: empty for 80 of 87 compiles. Recomputing the identity from the stored compile key with no sensitive path matched 76 of 82 lookups.
- `RUSTC_WRAPPER` is in the run key by name (`🔏️key/🟦️.ts:200`, `:363`). Our wrapper is named after the sealed sources and the bun path (`🚪️launch/🟦️.ts:25`, `:61`): every change of the sealed sources renames every run key (3 names in 3 hours).
- At 10:51 the contract went from 4 to 5. That renamed every compile key once, so those misses are expected and correct.

## What the two repairs would bring
- (a) Fixed identity of our wrapper in the key: 0 of the 85 against the runs looked up today; at most 1 counting older stored runs.
- (b) Also identify the executable by its bytes, contract kept in the run key: at most 2 of 85.
- Upper bound over 1.5 days for (a): the 72 copies.

## Decision
Do not build now. A new key for 0 of 85 is not worth its risk: the contract version would have to enter the run key, and that touches correctness.

## Do together at the next rise of the output contract version
All runs miss then anyway, so this costs no extra miss.
1. In the key, give our own wrapper one fixed name (match only `rustc-wrapper-<digest>[-<8 hex>][.exe]`, `🔏️key/🟦️.ts:200-203`). A foreign wrapper keeps its name.
2. In the SAME change, put the contract version into the run key (`unitKeyV1` skips it for `run:`, `🔏️key/🟦️.ts:261`; also the Python models). Today the wrapper name covers a change of wrapper behaviour; without the name something else must. `bytes:` identities carry no version at all.
3. Why this matters: build scripts probe the compiler THROUGH the wrapper (`$RUSTC_WRAPPER $RUSTC …`), so the wrapper can change what a run prints.
4. From then on, a change of wrapper behaviour that can change a probe result needs a new contract version. Say so where the version is declared.

## Not proven
- Whether the 72 copies differ only by the wrapper name. The environments of older runs are not stored; wasm and native target runs of one script can give the same content.
- That the 10:51 boundary is the contract bump: read from the times and the schema file, the old keys were not recomputed.
- The cause in `repo-cli` and in the first launcher repeat (the compile entries are gone or the run was not stored).
- Which features separate the two `serde_core` builds.
- That all stored executables reproduce byte for byte on another machine. This decides whether identity by bytes could ever replace identity by compile key in the fleet.
- One Mac, one afternoon. Nothing was run or changed.
