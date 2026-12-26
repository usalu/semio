# Review of `unit-key-rebased-stage` (2026-12-26)

## Verdict: land after a named fix (the stage as written must not land)

**Defect.** `neutralFrameV1` inserts `--remap-path-prefix=<unit cache>/n=<name>` **before** Cargo's remaps. rustc gives the last matching remap precedence. The unit cache is `<checkout>/.cache/b/r/m/u`, inside the checkout, so Cargo's `<checkout>=.` wins and every local compile records `./.cache/b/r/m/u/n` as its working directory. A worker records `.`. Result: local and offloaded compiles of **every** unit differ (today only units that expand a dependency's macro do), and debug info points at `n` as the base of all relative source paths. The stage's tests miss it: they put the cache outside the checkout.

**Fix** (prepared and tested): append the neutral remap **after** all remaps. Ready to land in `~/.local/share/semio/unit-key-after-batch3-fixed-stage` (batch 3 first, then this). 5 files differ from the pure rebase: `🧭️remap/🟦️.ts`, `🧭️remap/🧪️tests/🫙️neutral/{🔣️.json,🐍️.py}`, `🧪️tests/🙈️unreadable-source/{🔣️.json,🟦️.ts}` (new row "unit cache inside the checkout").

No wrong hit was found. The defect costs hits and debug paths, not correctness of results.

## 1. Cause: shown for the class, inferred for the 26 stored rows

Ran (pinned `nightly-2026-07-20`, rustc only, exit 0):
- `unit-key-review-svh-shape.sh`: dependency source hidden → exactly 16 `.rmeta` bytes differ, same length (the stored shape).
- `unit-key-review-unreadable-source.sh`: opt 0, opt 3, debuginfo 2: compiled in the checkout, readable and hidden differ; compiled in an empty directory, readable, hidden and a second checkout are equal.

Inferred: that the 20 SVH-only and 6 further rows of the evidence store are this cause. Digests were not matched against a reproduction of those crates. The 6 "equal crate hash" rows stay unexplained.

## 2. Key correctness

Read: the diffs of all code and schema files. **Nothing is removed from, mapped in or normalised out of the key by this stage.** The key is computed from the arguments before the neutral frame; the only key change is the contract `4` → `5`. One new refusal is stricter (`rust-source` declined → unit not shared). The risk is therefore only "compiled differently from what the key describes":

| Item | Finding | How known |
|---|---|---|
| `file!()`, panic `Location`, DWARF names | **change** from `x/y.rs` to `./x/y.rs` (local neutral and worker alike). The claim "mapped back to the recorded names" is not exact | measured with rustc |
| Source-reading users of `file!()` found by grep (bim, layout, rustc-gate tests, `fixture_json`) | use path joins, which accept `./` | read, not run |
| `include_str!` | relative to the source file, unaffected; absolute dependency-file paths are cut back to relative | measured; asserted by the stage test |
| `env!` | `CARGO_MANIFEST_DIR`, `OUT_DIR` unchanged; `PWD` is now `n`, not keyed | read |
| Proc macros | working directory is empty. The repo's macros use `CARGO_MANIFEST_DIR` / `local_file()`. A third-party macro reading relative to the working directory would now see nothing | read; full workspace not built |
| Build scripts | run keys include the builder's unit key, so they change too; runs themselves are not moved | read |
| Incremental | path made absolute; shared units strip it; local incremental state is rebuilt once | read / inferred |
| Relative flags not rewritten (`-C link-args=`, `-Z` paths, `--target x.json`) | would fail loudly in `n`, not hit wrongly. Not searched exhaustively | inferred |
| Offload worker | gets the source absolute, so records `./` like a local compile | read; determinism test passed |
| Linux, Windows | **not tested**. On Windows expect `.\`-style names | not verified |

Minor: the docstring of `outputContractLineV1` says Cargo hashes the line into file names; on a nightly Cargo only the fingerprint takes it. The lane test covers the fingerprint.

## 3. Old entries: cleanly separated

Read: every compile key goes through `unitKeyV1`, which appends `["determinism",version]`; the fleet (`remoteKeyV1`) and build-script keys are built on it. Old and new code use disjoint keys: no old entry is read by new code or the reverse. While both run, they share nothing, both sets occupy the cache, and each compiles for itself. Lanes: the new `-vV` line and the digest-named wrapper make Cargo recompile. Running builds keep their sealed old wrapper until they end.

The buggy variant was never run against the fleet cache as far as checked: no `n` directory exists in the hub's unit cache after my `stage cargo` run (the overlay's `.cache/b/r/m` links to the live one). So the fix can keep version `5`.

## 4. Rust file

Read: `producer_location` resolves `file!()` through the working directory, then the ancestors of the caller's manifest. With the empty directory the second branch is used. Observation paths may now contain `/./` (not normalised); no consumer comparing them as text was found, which is a grep, not a proof.
Ran: `repo stage cargo <stage> -- test -p semio-framework-native-build-compiler-resources --jobs 3` → exit 0, 4 passed.

## 5. TypeScript tests of the stage (`repo stage test`, one file each)

| File | Result |
|---|---|
| `🙈️unreadable-source` | 21 pass, exit 0 |
| `🫙️neutral` | 2 pass, exit 0 |
| `🔏️key` | 11 pass, exit 0 |
| `🏷️offered` | 4 pass, exit 0 |
| offload `🎯️determinism`, `🕸️wasm-cdylib` | exit 0 |
| offload `🏠️local-compile` | exit 0, **0 tests** |
| offload `🟦️.ts` | 46 pass, 1 fail (`wasmLinkedFloorMilliseconds`); live fails identically (`repo test-file`, run) |
| `🕵️leaks` | 12 pass, 1 fail: 20 s timeout on the loaded hub. With the limit raised in a probe copy it fails exactly as on live (`gate:final-wait` instead of `gate:fleet-unavailable`, 28 s): pre-existing |
| `💾️store/🗺️roots` | 5 pass, 1 fail; batch 3 repairs it (6 pass with batch 3) |

Probe with the stage's own wrapper code, cache inside the checkout (temporary probe stage, removed): **0 pass, 2 fail** (both wrappers, other bytes).

Not run: the other unit-cache and offload test files; type check (left to the landing gates, also for the fix).

## 6. Overlap with batch 3 and live

- Stage bases against live: 23 of 23 match. Batch 3: 97 of 97 match (not landed when checked).
- One shared file: `💾️store/🧪️tests/🗺️roots/🟦️.ts`. Different hunks, `diff3 -m` exit 0. Rebase: `~/.local/share/semio/unit-key-after-batch3-stage`. Its base for that file is batch 3's version, so it matches live only after batch 3 landed. Originals unchanged.

Fixed stage on top of batch 3 (temporary combined stage, removed):

| File | Result |
|---|---|
| `🙈️unreadable-source` (with the new row) | 23 pass |
| `🫙️neutral` | 2 pass |
| `📤️uploader` | 16 pass |
| `💾️store/🗺️roots` | 6 pass |
| `📸️snapshot-roots` | 6 pass |
| offload `🎯️determinism` | 8 pass |
| offload `🕸️wasm-cdylib` | 8 pass |

## After landing

Two-machine proof still missing: one local and one offloaded compile of the same units must give equal digests, and `divergences.hourly` must show no new `rlib+rmeta` rows.
