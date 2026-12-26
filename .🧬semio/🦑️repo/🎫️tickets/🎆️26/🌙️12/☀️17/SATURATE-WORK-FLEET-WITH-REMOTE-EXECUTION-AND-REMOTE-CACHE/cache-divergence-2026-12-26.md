# Why two Macs miss each other's Rust units (2026-12-26)

## Answer

The sources are the same. rustc gives other bytes under the same key, and every dependent then keys on those bytes.

The largest cause is known and already fixed in a package that **was never landed** (`unit-key`, 22 Dec, report `unit-key-2026-12-22.md`): rustc reads the source of a dependency's macro when the recorded name finds a file from its working directory, and records whether it could. A checkout can, the private input folder of a worker cannot. The live policy has contract 4 with 8 rules; `neutral-compiler-directory`, `rust-source-remap-or-unshared` and `lane-fingerprint-names-contract` are not in it.

The package is rebased onto today's tree as `~/.local/share/semio/unit-key-rebased-stage` (not landed).

## Data

- The cache server's divergence counter: 1381 since 17 Dec, 1378 of class `unit` (rate on 26 Dec about 10 an hour, one sample).
- Byte comparison: all 64 `unit` entries of the evidence store, 23 Dec 22:20 to 26 Dec 01:14. These are the newest kept, not a random sample.
- Scripts: `cache-divergence-fetch.ts` (downloads the evidence), `cache-divergence-classify.py` (the classes), `cache-divergence-macho.py` (linked outputs), `cache-divergence-bytes.py` (first differing bytes).

## Counts per cause (64)

| Cause | n | What the first differing bytes are | Makes dependents miss | Standing |
|---|---|---|---|---|
| **(a) source differed** | **1** | `out/run.json`: the package digest differs. The package is a test probe (`seen`) | – | measured |
| **(b) crate hash only** | 20 | the 16 bytes of the crate hash (SVH) about 500 bytes before the end of `.rmeta`; same 16 bytes in `.rlib`; `.semio-deps` differs only in `svh` | yes | SVH position measured in all 20; source readability as cause inferred from the reproduction below |
| (b) crate hash and flags | 5 | one byte `01`/`00` plus 8 bytes of an item hash (`job_park`, `replication_wire_core`, `wasmparser`), or reordered tables (`job_clock`, `manifest_mutation_inputs`), plus the SVH | yes | cause inferred (same family), not reproduced byte for byte |
| (b) other metadata length | 1 | `libwgpu.rmeta` 1,766,820 / 1,771,072 bytes; `.rlib` differs only in 16 bytes | yes | cause inferred |
| (b) equal crate hash, other bytes | 6 | 28 to 291 bytes of reordered or differently encoded tables inside `.rmeta` | yes | **cause not identified** |
| (b) other SDK and linker | 15 | Mach-O offset 1944: `LC_UUID` (16 bytes); 1977 and 1989: `LC_BUILD_VERSION` SDK 27.2 / 27.3 and ld 27106.1 / 27200.0 | no | measured |
| (b) strip did not happen | 5 | string table and code signature; same symbols. After `rust-objcopy --strip-debug` both sides are identical except the signature identifier (my two file names) | no | measured; one entry shows `stripping debug info with rust-objcopy failed: signal: 6 (SIGABRT)` |
| (b) embedded path | 2 | `__TEXT`: `/semio/workspace/build.rs` against `index.crates.io-…/<crate>/build.rs` | no | measured; both on 24 Dec |
| **(c) stderr only: `xcrun` noise** | 8 | `/var/folders/<random>/T/xcrun_db-<random>` in sandbox warnings, or the warnings present on one side only | no | measured |
| (c) stderr only, other | 1 | kept copy not stored | no | open |

Totals: **(a) 1, (b) 54, (c) 9.** 32 of the 64 (the `.rmeta`/`.rlib` rows) can turn into misses of dependents.

- `.rmeta.semio-deps` is never the only differing file. It repeats the crate hash and causes nothing by itself.
- Why (b) "no": a dependent keys a proc-macro library and a build script by the identity of the unit that built it (`externIdentityV1`, `buildScriptIdentityV1`), not by its bytes. These 22 refusals cost an upload and fill the divergence list; they do not cost hits.
- **(a) is 0 among the compiled units.** `.rmeta` records an MD5 per source file. In the 31 metadata pairs of equal length no such 16-byte group differs besides the SVH.

## The decisive reproduction

Pinned toolchain `nightly-2026-07-20`, two tiny crates on the hub with `rustc` only (no Cargo, no fleet run):

| Change between two compiles of the dependent crate | Difference in `.rmeta` |
|---|---|
| none | none |
| comment of equal length edited | 16 bytes: the source MD5 (end − 438); SVH unchanged |
| function body edited | 16 bytes MD5 **and** 16 bytes SVH |
| dependency's source file hidden | 16 bytes: **SVH only** (end − 349) |
| dependency's source hidden, `-Copt-level=3`, generic and `#[inline]` users of its macro | `.rlib` 22,120 / 22,080 bytes, 27 differing ranges |

The fourth row is the shape of the 20 stored pairs. The last row shows the same cause can change tables and lengths too.

A fleet build on two workers was not run: the evidence and this reproduction settle it, and a release build needs the workers' memory.

## The evening logs

`[units] miss … nearest: … differs in …` compares with the most similar stored key, not necessarily with the same source.

| Log | Miss lines | Only dependencies differ | Also something of its own |
|---|---|---|---|
| dictionary (g1-m11) | 327 | 326 | 1: `source` (`semio_framework_kernel_history`), a real edit |
| text | 10 | 10 | 0 |
| brep | 2 | 1 | 1: `args.codegen,args.link,args.unstable` |
| bim (g1-m18) | 51 | 0 | 43 `platform,toolchain` (no entry for this platform and toolchain), 8 other compiler flags |

In the dictionary log 48 lines name `semio_framework_value_retirement` as the differing dependency. The evidence holds two SVH-only refusals of exactly that crate (kept g1-m18, refused g1-m11, 00:19). That these are the same bytes is inferred: digests were not matched.

## Fix 1 (staged): compile in an empty directory

`~/.local/share/semio/unit-key-rebased-stage`: the 23 files of `unit-key`, 3-way merged onto the live tree. Addresses the first three (b) rows: 26 of 64, or 26 of the 32 that cost hits.

- The compiler runs in an empty directory with absolute paths that are mapped back to the recorded names, so no machine can read a dependency's source.
- Contract 4 → **5** (live has used 4 since the package was written), rules pinned.
- Merge decisions: dependency files get the frame spelling first and the canonical form only for units that do not observe compiler resources; `spellCargoDepInfoV1` and `pinMaximumBytes` of live are kept.
- It contains one Rust file (`🏃️process/…/🧮️compiler/🦀️.rs`, a build library, not the native `repo` binary). Land it with or before the rest, never after. Its Rust tests were **not** repeated today (no local Cargo).

Cost: every lane compiles every Rust unit once more (about 1.05 GiB of unit cache per complete set, measured 22 Dec; lane disk about that plus 1 GiB until the sweep, estimate). Compiler messages lose the source snippet of macros from other crates. Contract 4 entries are no longer read. Changing files under `🦑️repo` makes all workers restart their promotion. Land in a quiet window: seed one Mac, then start the others (plan in `~/.local/share/semio/unit-key/README.md`).

### Test results (stage overlay, 26 Dec, hub load 50 to 70)

| Test files | Result |
|---|---|
| `🙈️unreadable-source` (the new law) | 21 pass, 0 fail |
| `🔏️key` / `🧭️remap` + `🔗️link-names` + `🫙️neutral` | 11 / 22 pass, 0 fail |
| `🖼️frame`, `🌍️cross-root`, `🧳️portable`, `🚩️flags`, `🏷️offered` | 58 pass, 0 fail |
| offload `🎯️determinism`, `🕸️wasm-cdylib` | 16 pass, 0 fail (`🏠️local-compile` ran 0 tests) |
| `🕵️leaks` | 12 pass, 1 fail (20 s timeout); same case fails on live |
| `💾️store/🗺️roots` | 5 pass, 1 fail; same case fails on live |
| `🔭️cutoff` | 4 pass, 1 fail; same case fails on live |
| `📤️uploader` | 15 pass, 1 fail; same case fails on live |
| offload `🟦️.ts` | 46 pass, 1 fail: `wasmLinkedFloorMilliseconds` missing in the schema, recorded as red on live on 22 Dec, not re-run on live today |
| type check | 44 errors with the stage, 44 with the live files of the same list |

Not run: the rest of the unit-cache and offload test files (253 on 22 Dec).

## Proposed, not staged

| For | Change | Cost |
|---|---|---|
| equal-hash rows and any future nondeterminism | **Wire `convergeV1`** (`🧿️canonical`): after a compile, adopt the fleet's first output before anything keys on the local one. It exists with a test, and nothing calls it | one lookup per compiled unit; a wrong swap under pipelining is the risk, needs its own stage |
| `xcrun` noise (8) | drop the `xcrun_db` diagnostics in `canonicalStreamV1`. `SDKROOT` removes rustc's own call, not the `cc` shim's; `xcrun_nocache=1` changed nothing (tried) | a few lines and a law |
| strip (5) | after a linked Darwin compile with `strip=debuginfo`, run `rust-objcopy --strip-debug` in the wrapper; if it fails, do not share. Registry crates hide the warning (`--cap-lints allow`), so stderr cannot be the signal. Why it aborts is open (it worked under the worker's sandbox profile on the hub) | one process per linked unit |
| SDK (15) | bring the SDK 27.2 Macs to 27.3 (g1-m17 is the 27.2 side in the pairs where it can be told). No hit-rate gain, less noise | operator action |
| embedded path (2) | check that an offloaded registry build script records the registry name; not seen since 24 Dec | small |

No native change is needed, so there is nothing for the native rollout hold.

## After landing, measure

On two workers of one platform with the new code, build one crate set on both and compare: no new `rlib+rmeta` rows in `repo remote-cache status` `divergences.hourly`, and the second machine reports fleet hits. That is the two-machine proof that does not exist yet.
