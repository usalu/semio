# Unit Cache: One Canonical Output Per Key

Status: implemented and tested. Three parts: the determinism probe (cause found), the toolchain identity by content, and canonical output convergence (`🧿️canonical`).

## 1. Evidence

- `cut-path-independent-crate-identity.md` section 8: one key (`control-physical` host, `cb08b031…`) produced two crate hashes (SVH `4aa491c8…`, `77807aad…`); the `.rmeta` files differ only in the 16 SVH bytes. Compiles on three machines, whichever output the local store or the fleet held at a lookup was restored, so every dependant got a new extern digest, a new key and a recompile (589 of 651 units in the second cut). `repo remote-cache evidence` lists more `.rmeta` divergences under one key.
- The key's toolchain part was the digest of the `rustc -vV` text only.

## 2. Determinism probe on this host (nightly-2026-07-20, aarch64-apple-darwin)

Fixture in this ticket's `🗑️generated/svh-determinism` (scratch, removable): a proc-macro crate, a library using it plus `include_str!` and `#[path]`; same argv, three separate rustc runs each.

| variant | SVH over 3 runs |
|---|---|
| library with `include_str!` and `#[path]`, no proc-macro | one value (stable) |
| library using a proc-macro that iterates a `HashMap` (std `RandomState`) | three different values; `.rmeta` differ in exactly the 16 SVH bytes (offsets 2909..2924) |
| same proc-macro with `BTreeMap` | one value (stable) |

Cause: expanded tokens of a proc-macro whose output order depends on a per-process random hash seed enter the crate hash. This reproduces the exact signature of the incident (equal size, 16 differing bytes, equal `-C metadata`, equal key) without any path or machine input. The real `semio-framework-value-control-physical` depends on `serde` with `derive` only (no own proc-macro; `serde_derive` is deterministic) and its plain-rustc compile was already measured stable in section 8, so its two hashes come from a producer-side difference not reproduced on this host (the toolchain build behind the same `-vV` text is the open candidate; part 3 below makes any such difference a different key). The repository's own proc-macro crates were scanned for `HashMap`/`HashSet`/time/env use; `HashSet` appears only as a membership set (`seen`), the `HashMap` of the machine analyzer is a name index, so no own macro was changed. Any third-party or future macro with an unordered iteration produces this class, which is why a source fix alone cannot make keys stable: the cache must converge on one output per key (part 4).

## 3. Toolchain identity by content

`🔩️toolchain/🟦️.ts`: `toolchainContentV1(sysroot, memo)` digests (SHA-256 of sorted `<relative path>\0<file digest>\n` lines)
- `driver`: `bin/rustc[.exe]`, `librustc_driver*`/`rustc_driver*`, `LLVM*` and `std-*` dynamic libraries beside them (`bin/` and `lib/`);
- `targets[<triple>]`: every file below `lib/rustlib/<triple>/lib` (depth 3), per installed target.

File digests are kept in `<root>/tcc-<hash>.json` by size, mtime and inode, so an unchanged toolchain is hashed once; the answer is also kept one minute per process. Cross-platform (Windows `.exe`/`.dll` names, `/` joins in the digest).

Where it enters:
- `toolchainIdentityV1` (key `toolchain:` component, also the build-script run key and `unitToolchainV1`): the `-vV` text (or the launcher's `SEMIO_UNIT_CACHE_TOOLCHAIN`) plus a last line `content: <driver + host std digest>`.
- `compilerReleaseV1` (`🛰️fleet/🪪️identity`): `digest = sha256(text + content digest of the host)`, which is `platform.rustc` of the fleet key and the slot; `targets` carries the per-target digests.
- Host-independent units (WebAssembly libraries): `neutralReleaseV1(release, target)` and `unitToolchainOfV1` use the text without the host line plus only the standard-library digest of the unit's target, so Linux, macOS and Windows workers still share, but a worker whose `wasm32` library differs does not. A toolchain whose content cannot be read is `content:unavailable` and shares a key only with another such one.
- Releases built without content (tests, older callers) behave as before.

## 4. Canonical output per key

`🧿️canonical/🟦️.ts`, schema `🧿️canonical/🧬️schema/🔣️.json` (policy, bilingual messages).

- Reading the SVH without a compiler: `rmetaCrateHashV1` / `fileCrateHashV1` parse the `.rmeta` (magic, little-endian root position at byte 8, tag `0`, length, target triple, marker `0xc1`, 16-byte little-endian hash). Anything else returns `undefined` and the compiler (`currentHashV1`) is asked. Verified against `rustc -Zls=root` and an independent Python reading (host and `wasm32-wasip2`).
- Record: `<root>/fl/canonical/<key[0:2]>/<key>` = `{svh, origin: fleet|local|compiled|offloaded, atMs}`; first writer wins locally (`recordCanonicalV1`), replace is explicit.
- Convergence after a compile (`convergeV1`, called in the miss path of `📜️script.ts` before any `markExternIdentity`, `markProducerKey`, publish or upload, for local and offloaded compiles alike): if the fleet may hold a canonical output (a fleet is configured and reachable, and this process did not hold the granted claim, or lost it) the unit is fetched and restored quietly over the compiler's own files (copies kept by `stashFilesV1`, put back if the restore fails). The adopted output is recorded, nothing is published, and the unit returns 0, so dependants are keyed against the canonical bytes. A granted claim means this compile is the first writer: it becomes canonical. Without any fleet answer the record is kept when it agrees, written when absent, and replaced (event `canonical`, counted, bilingual line) only when it names a hash nobody can deliver.
- Restore guard (`serve` in `📜️script.ts`): the SVH of every restored unit is judged against the record. `first` records it; `same` serves; `diverged` from the local store is refused (`entryMissReason: diverged`, event `canonical`) when a fleet is configured, so the fleet's canonical output or a recompile follows; a fleet-delivered output is authoritative and moves the record. A machine therefore never swaps an output it already served for a key by another SVH while the fleet could still deliver the canonical one.
- Not covered on purpose: path-dependent (`leak`) or root-scoped keys, and incremental sessions (their outputs are local-only), keep today's path.

## 5. Files

New: `🔩️toolchain/🟦️.ts`, `🔩️toolchain/🧪️tests/🟦️.ts`, `🔩️toolchain/🧪️tests/🐍️oracle/🐍️.py`, `🧿️canonical/🟦️.ts`, `🧿️canonical/🧬️schema/🔣️.json`, `🧿️canonical/🧪️tests/🟦️.ts`, `🧿️canonical/🧪️tests/🐍️oracle/🐍️.py` (all below `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/`).
Changed: `🔏️key/🟦️.ts` (`toolchainContentOfV1`, `toolchainIdentityV1`), `🛰️fleet/🪪️identity/🟦️.ts` (`CompilerReleaseV1.targets`, `compilerReleaseV1`, `neutralReleaseV1(release, target)`), `🛰️fleet/🟦️.ts` (target-aware neutral release), `📜️script.ts` (restore guard, post-compile convergence), `💾️store/🟦️.ts` (`diverged` miss reason), `🧬️schema/🔣️.json` (`diverged`, event kind `canonical`).

## 6. Tests

Run with the pinned bun (the `repo test-file` queue did not admit the run within the wait limit and was cancelled), `RUSTUP_TOOLCHAIN=nightly-2026-07-20`, `SEMIO_TEST_ARTIFACT_DIR` outside the checkout.

New:
- `🔩️toolchain/🧪️tests/🟦️.ts` (4 pass): any changed byte of compiler, driver, host std or `self-contained` file is another identity; another target's library is not part of the host identity; for a host-independent unit another compiler binary or driver is the same release and another library of its target is not; digests equal the Python oracle (`🐍️oracle/🐍️.py`) on a fake sysroot and on this machine's real sysroot; the memo hashes a file once.
- `🧿️canonical/🧪️tests/🟦️.ts` (6 pass): the crate hash read from the `.rmeta` equals `rustc -Zls=root` and the Python oracle for host and `wasm32-wasip2` (damaged or foreign files read as `undefined`); simulation of two producers of one key with different SVH (real rustc, proc-macro iterating a `HashMap`): the dependant keys differ without convergence (the hazard) and are identical after the second producer adopted the fleet's first output (`kept`/`adopted`, record origin `compiled`/`fleet`); no-fleet rules (kept, kept, replaced only when nobody can deliver, adopted over a replaced record); first-writer-wins record and `diverged` judgement; stash/restore of the compiler's files; bilingual messages.
- `🔏️key/🧪️tests/🧠️memo/🟦️.ts` (2 pass): updated for the content line (a stated toolchain keeps its text and gains `content:`; one more launch for the host line).

Regression (each file alone): 36 of 39 files of `🔏️key`, `🛰️fleet`, `✅️complete`, `🏗️buildscript`, `🧪️tests/🪪️cut-identity`, `🔁️churn`, `📋️manifest`, `🆔️metadata` pass fully, including the real Cargo + wrapper runs (`🌳️rooted` 5 pass, `🪪️cut-identity` 6 pass, `✅️complete` 9 of 10). The failures that remain were reproduced with the new behaviour switched off (restore guard, convergence and content digest disabled) and are therefore not caused by this change:
- `✅️complete`: "entries made under a lane of the previous identifier length ..." (two `libpa-*.rmeta` in the new lane);
- `🧪️tests/🆔️metadata`: "a body edit of a library keeps its metadata ..." (`b` is a miss);
- `🛰️fleet/🧪️tests/⚡️pipeline`: source regex expects `awaitFleetSettlesV1();return 0;` but the source has `placement("fleet-cache")` between (pre-existing text);
- `🛰️fleet/📊️counters`: Python rendering of the ledger lines (unrelated);
- `🛰️fleet/🧪️tests/🔢️count/🟦️.ts` is a compiler shim, not a test.

## 7. Open points

- A wrapper that already holds the granted fleet claim is the first writer and skips the fleet question; a host compile that completes with the fleet down and a different SVH than the local record replaces the record (counted event `canonical`, bilingual line) and is corrected the next time the fleet answers. Fleet-side enforcement stays as is (first writer wins, conflicting writes refused).
- The SVH of the real `control-physical` pair was not reproduced locally; with content-based toolchain keys a toolchain-build difference between workers can no longer produce one key with two outputs, and the convergence removes the effect of any other source (proc-macro order, environment, time).
- The `canonical` record has no garbage collection (about 150 bytes per key below `<root>/fl/canonical`).
