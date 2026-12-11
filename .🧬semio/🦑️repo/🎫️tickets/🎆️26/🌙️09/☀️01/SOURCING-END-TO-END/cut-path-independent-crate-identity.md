# Cut-Path-Independent Crate Identity

Status: the premise of the audit is only half right. Cargo's own identity does follow the cut path (exact input below), but the unit cache already neutralises it. The recompiles of the second pass come from a different, still open cause. No launcher or wrapper behaviour was changed; a regression test now pins the measured facts.

## 1. The exact varying input (Cargo level)

Cargo hashes a path package by its location relative to the workspace root when the package lies below that root, and by its absolute path otherwise (`SourceId::stable_hash`). The Sourcing build is `--manifest-path <cut>/🌎️hub/Cargo.toml`: the workspace root is `<cut>/🌎️hub`, and 455 of its path dependencies are `../…` (framework, `✏️s`), i.e. outside the root. Their absolute path, which contains the cut digest, enters their `-C metadata`, `-C extra-filename`, package id, fingerprint and `build/<pkg>/<hash>` directory, and every dependant inherits it through its dependency hashes. That is the 714 of 714 changed hashes of the audit.

Measured with real Cargo (nightly-2026-07-20) on a two-crate fixture, identical content in two roots:

| layout | `-C metadata` equal across the cuts |
|---|---|
| workspace `<cut>/hub`, path dependency `<cut>/ext` (the hub shape) | no (`c7c6…`/`5a7f…`, `a909…`/`7e26…`) |
| workspace root `<cut>` enclosing every package | yes |
| the hub shape reached through one stable symlink alias via `--manifest-path <alias>/hub/Cargo.toml` | yes (Cargo keeps the alias spelling; `cd` into the alias does not, it canonicalises) |
| `-Zroot-dir=<cut>` | no effect on the hash |

Not the cause: `RUSTFLAGS`, `--remap-path-prefix`, target/build-dir, `CARGO_MANIFEST_DIR`; none enter the hash, and the unit-cache key is already independent of all of them (`🆔️metadata`, `🌍️cross-root`, `📸️snapshot-roots`).

## 2. Why this is not what costs the hour

The wrapper replaces `-C metadata` and `-C extra-filename` by a canonical, slot-level value (`canonicalMetadataV1`), links the outputs back under Cargo's names, and keys units without the cut path. Cargo reports `fresh:false` for every unit in a new cut, but the wrapper answers from the cache. Measured twice:

1. Real Cargo + real wrapper, hub-shaped fixture in two cut roots (`🪪️cut-identity`, layout `outside`): Cargo's metadata differs, the second cut is served by unit-cache hits for both crates, the unit-cache keys and the crate hash (SVH) of the outputs are equal.
2. Lookup log of the real launch (`.cache/b/r/m/u/y/lookups*.jsonl`, lane `g`, cut 1 window 22:03–22:14 against cut 2 window 22:29–23:10): 651 units in both, 589 with a new key, 62 with the same key. Every one of the 589 differs in at least one `extern:*` digest and in no other component except 3 `roots` and a few real edits; no crate differs only by path. The log reports `936 reused` in the second pass: these are the units whose key was stable.

So the second pass rebuilt ~800 units because of an extern-digest cascade, not because identity followed the path. Chain roots (units whose key is stable or whose dependencies are unchanged, yet whose output differs): in the wasm lane tree only `semio-framework-value-retirement` (same key `c15152f5…`, same dependency hashes, same bytes of the `.rmeta` except the 16 crate-hash bytes: `384c0625…` against `e458600e…`); in the host tree `semio-framework-value-control-contract` and `semio-framework-value-derive-expansion`. Their dependants embed that crate hash, so every dependant gets a new extern digest, a new key and a recompile, and its dependants after it.

## 3. What was not found

Why the crate hash of those three units differs between cuts was not isolated. Ruled out by measurement: sources of the closure (byte-equal in both cuts, 17 of 17 files), dependency crate hashes (equal), diagnostic file names (equal, workspace-relative), `-Z threads` (deterministic on `regex-syntax` and `memchr`), the framing of `#[path]` modules (equal SVH in a synthetic frame with the wrapper, across cut roots), env dependencies in the dep-info (none). A cut-named root is stable inside one cut (two compiles in cut 2 gave one digest). Next probe: compile `semio-framework-value-retirement` once from each cut through `wrapRustcV1` with the dependency files of one build (`wit_bindgen-f752…` of the older generation was no longer in the lane, which stopped the replay), and diff `rustc -Z incremental-ignore-spans` / `-Z dump-mir` output.

## 4. Design verdicts

- Stable per-lane alias for Cargo (symlink retargeted at the cut): Cargo-neutral (table above), but the wrapper then misses: in the `alias` layout the second cut's `ext` compiled again (key differs on `source:`), because frame and snapshot logic resolve real paths (`realPathV1`, `checkoutSnapshotRootOfV1`) and see the cut behind the alias. Wiring it needs the custody checks (`basename(root) == receipt digest`) and the real-path logic reworked, and it shares one path between concurrent builds of different cuts (the objection of `cargo-cross-cut-unit-reuse.md`). Not applied.
- Workspace root enclosing every package: needs the hub manifest at the cut root; a change of the hub layout, not of tooling. Not applied.
- `--remap-path-prefix` and `CARGO_*` normalisation: cannot change Cargo's own hash; the wrapper does the equivalent for the compiler already.
- Therefore the clean long-term fix for the recompiles is the open cause in section 3, not the Cargo identity.

## 5. Files

- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧪️tests/🪪️cut-identity/🟦️.ts`, `🔣️.json`, `🐍️.py` (new).

Test: three layouts through real Cargo and the real wrapper in two cut-named roots; asserts Cargo's metadata equality per layout, the independent rule (`🐍️.py`, Cargo's `stable_hash` rule re-implemented), and for the layouts that run through the unit cache: both crates served in the second cut (hit or Cargo-fresh), no miss, equal keys, equal SVH of the outputs. Result: 4 pass, 0 fail (`bun test`, pinned bun, toolchain from `rust-toolchain.toml` via `RUSTUP_TOOLCHAIN`; `SEMIO_TEST_ARTIFACT_DIR` must name a directory outside every checkout).

## 6. Follow-up probe: do macro tokens carry the cut path?

Answer: no. The hypothesis (expanded tokens embed the cut digest) is refuted; a different, path-dependent input was found and measured, and it is already neutralised in the wrapper.

Roots, re-measured with fresh `rustc -Zls=root` (the `.semio-deps` sidecars are stale and had mislabelled `control-contract`): host `semio-framework-value-control-physical` and `semio-framework-value-derive-expansion`, wasm `semio-framework-value-retirement`. `control-contract` differs only because its dependencies `control-physical` and `control-reply` differ.

Evidence against token output:
- `-Zunpretty=expanded` of `control-contract` in cut 1 and cut 2: byte-identical (307,586 bytes), no `.l/3f08` in either.
- `strings` over the `.rmeta` and `.rlib` of all three roots: no cut digest, no `.l/3f08`. The two `control-contract` `.rlib` differ in exactly 16 bytes (the crate hash).

What does move the crate hash: the file names the compiler records. `control-physical` has `include_str!("../../../…/🔣️.json")`; the others mount modules by `#[path="../../…"]`. Plain rustc on the real sources, cwd = package dir, Cargo's flags, two cut roots:

| remap flags | crate hash equal across cuts |
|---|---|
| none | no |
| `--remap-path-prefix=<pkg>=…` with scope `all` (or no scope) | yes |
| the same with `--remap-path-scope=object` (the repository's `trim-paths`) | no (`c1d4b1aa…` / `da925ce4…`) |

So `trim-paths = "object"` leaves the names of included and mounted files unremapped in the metadata hash. The wrapper already rewrites the scope to `all` (`PATH_NEUTRAL_FLAGS_V1`); through the real wrapper, on the real `control-physical` in both real cuts, the hash is equal (`f1d8fbd4…` twice), and so on a synthetic crate with `include_str!` and `#[path]`.

Remaining suspect: units whose compile does not go through that rewrite. The event log shows `control-physical` (host `cb08b031`, wasm `43ac9e6f`) is an `offload-run` in every pass: offloaded and fleet-restored outputs. Offload ships `plan.arguments` and builds its own remaps (`offloadRustcCommandV1`, `🗺️paths`); whether the scope `all` reaches the worker was not verifiable here (no worker in this session). Next step: assert in `offloadRustcCommandV1`'s test that the shipped argv contains `--remap-path-scope=all` and, with a worker, compare the hash of an offloaded and a local compile of one `include_str!` unit.

Design (a), a stable per-lane path for every cut, is therefore not justified by this cause (the hash is already path-neutral where the wrapper compiles), and it carries the symlink/custody/wrapper-miss hazards of section 4. Not implemented. (b) is moot: no own macro emits the path.

Regression added to `🪪️cut-identity/🟦️.ts`: a crate with a mounted module and `include_str!`, two cut roots, scope `object` as Cargo gives it; asserts the plain compiler gives two crate hashes (the hazard, third-party oracle) and the wrapper one. Whole file: 5 pass, 0 fail.

## 7. Offload and worker path (follow-up)

Verdict: the offload path is neutral, no fix was needed.

- The wrapper rewrites the scope to `--remap-path-scope=all` (`script.ts`, line 189) before `args`, the key and `planOffloadV1` exist. The planner copies unknown arguments through unchanged, and `offloadFrontEndArgumentsV1` only maps `threads=N`. So the shipped argv carries the neutral scope exactly once.
- `offloadRustcCommandV1` puts `--remap-path-prefix=@root=<SEMIO_CWD_NAME>` first, so the worker's materialised root, whatever it is, maps to the same virtual name as the client's cut root (`<root>=<nameOf(shipped)>` in `SEMIO_REMAPS`). Under scope `all` these remaps apply to the metadata too, so the crate hash does not depend on either root.
- The worker-side validator (`🧱️actions`) accepts the scope as given and does not rewrite it.
- Test added to `offload/🧪️tests/🎯️determinism/🟦️.ts`: the shipped argv has one scope equal to `PATH_NEUTRAL_FLAGS_V1`, the `@root` remap, and no requester path. A real rustc run at two different worker roots gives rmeta and rlib bytes (crate hash included) equal to the local compile.
- Existing tests in the file already compared local and worker bytes at different roots. A pre-existing failure remains there: the `proc-macro` case differs in `libt-def456.dylib` (464192 against 423104 bytes). It is a native link artefact (darwin link flags on the worker side), not the crate hash, and my change did not touch it.
- Remaining suspect for the 800-unit cascade: the `object` scope on a path where the wrapper is not in play (units run without unit-cache settings keep Cargo's scope).

## 8. Evidence of the real launch: one key, two crate hashes (no root cause fix landed)

Verdict: the divergence is real and now pinned to a class, but its single input was NOT isolated; no production code was changed. What is proven, what is ruled out and the next probe are below. The lanes of the launch (`.cache/b/r/m/u/l/p541fad`) were removed by garbage collection while this probe ran, so only the numbers recorded before that remain.

### Proven (real artifacts of both cuts, read before the lane vanished)
- Host `semio-framework-value-control-physical`, key `cb08b031…` in every lookup of both cuts (`y/lookups*.jsonl`: all key components and values byte-equal across 6 attempts): cut 1 lane output `rmeta` sha256 `bfe82db5…`, crate hash `4aa491c8…`; cut 2 lane output sha256 `2636a879…`, crate hash `77807aad…`. The two `rmeta`/`rlib` differ in exactly 16 bytes (the crate hash; 16 of ~451,000), `.semio-deps` differ only in `svh`, the dependency crate hashes, the dep-info (workspace-relative) and the `-C metadata` (`2c637202…`) are equal. The wasm `control-physical` (key `43ac9e6f…`) is byte-identical in both cuts (`f7cc01b7…`).
- So the unit-cache key is not a function of the output: one key maps to at least two crate hashes. Every dependant embeds the crate hash, so each one gets a new extern digest and a new key (the cascade of section 2).
- Origins (`x/g.jsonl`, `x/offload.jsonl`): cut 1 output = `offload-run` on `ueli-workstation-mac-mini…` (22:10). Cut 2 lookups: `fleet-hit` at 22:27, then `miss absent` + `offload-run` on `Uelis-Mac-mini…` (22:57; the breaker of the fleet was `down` from 23:08), a local compile at 23:08 and a `fleet-hit` again at 23:17 (the restored lane output `2636a879…`). The same key was compiled 5 times by 3 different machines within the day; whichever output the local store or the fleet held at the moment of a lookup was restored. `repo remote-cache evidence` lists 3 further `rmeta` divergences under one key between machines (`ui_contract_values`, `ui_contract_presentation`, `repo_dashboard_launcher`, 181 differing bytes) and ~40 refused `build_script_build`/dylib/stderr writes: the fleet keeps the first writer and refuses the rest, so the divergence is a known property of the fleet today, not an accident of this launch.
- Not the flag Cargo gives: Cargo gives `--remap-path-scope=object` as one plain argument (checked with a spy rustc under `-Z trim-paths`), so the rewrite in `script.ts` line 189 fires; units without `trim-paths` (build-override: proc macros, build scripts) get no scope and rustc defaults to `all`, so `trim-paths` need not be set repo-wide.

### Measured on the real crate (the real `🦀️.rs` of both cuts, rustc nightly-2026-07-20, Cargo's own argv, scope from `none`/`object`/`all`, `--remap-path-prefix=<cut>=/cut`)
| variant | crate hash cut 1 / cut 2 |
|---|---|
| no scope or `all` | `dc9d6f8e…` / `dc9d6f8e…` (equal) |
| `object` | `f39ef72c…` / `05bc8732…` (differ, and 3,198 bytes of the `rmeta` differ) |
| `-Z threads=8` in any of them | unchanged |

An output produced under `object` therefore differs in thousands of bytes, not 16: the two real artifacts were NOT produced under an un-neutralised scope.

### Ruled out by experiment (small crate with `#[path]` and `include_str!`, now a test)
Front-end threads (`-Z threads=1/4/8`), `-Z no-parallel-backend`, `-Z temps-dir`, `-C link-arg` (darwin `oso_prefix`, `-Wl,-S`) leave the crate hash and the `rmeta` bytes unchanged. `-C incremental` changes the crate hash and also the size of the `rmeta` (the real pair has equal size, so it was not an incremental session; the wrapper already marks session outputs local-only). A proc-macro compiled with or without scope `all` at two roots does not change the hash of its user. Only `object`/an unremapped scope makes the hash a function of the root.

### What the evidence leaves
An input that is hashed into the crate hash but stored nowhere in the `rmeta` differs between the machines that compile one key. It is neither the remap scope, the thread count, the incremental session nor a macro path. Candidates still open: a toolchain build difference between workers that `rustc -vV` does not show (the key's `toolchain:` component is the digest of `-vV` text only), or tracked options of the worker path that are not in the key. Next probe (needs a live fleet): ask both machines for `rustc -Zls=root` of the same restored `rmeta`, plus `rustc -vV --verbose` and `-Zunpretty=hir`/`-Zdump-mir` of `control-physical` at both, and diff.

### Hardening candidate (not applied, needs a decision)
Restores are unchecked: neither the local nor the fleet restore compares the crate hash of the restored output with the one this lane already built its dependants against. A lookup-time guard (record the crate hash of the first output a lane served per key and refuse a second, different one) would turn the silent cascade into a visible, counted refusal; it needs the lane ledger and was left out until the cause is known.

### Test and files
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧪️tests/🪪️cut-identity/🟦️.ts`: new test "the crate hash ignores threads, backend, temporaries and linker arguments, and differs under an incremental session" (compiler as oracle). `repo test-file`: 6 pass, 0 fail.
- Scratch of the probe (cut replays, spy compiler) in this ticket's `🗑️generated/svh-probe`; its Cargo run also wrote default-lane `d` build output under `.cache/b/r/m/u/l/d/b` (Cargo's own output, nothing by hand).
