ready to land: KD1a (canonical request shape, cross-lane vectors, divergence report; precheck OK) then KD1b (one feature set per request via resolver feature-unification=workspace); the emit class is NOT staged (see below).

# KD1 - one unit key per crate, target and features across requests, lanes and roots

Stage: /Users/ueli/semio-wave-sp/1206/KD1/a (queued as KD1a, front of the queue).

## Dedupe
RX1 (offload fallbacks) does not overlap. Existing `workspaceFrameV1`, `frameRootV1`, `portableRootsV1`, `toolIdentityV1`, `laneNeutralV1` already neutralise root, lane and wrapper path; KD1a does not redo them, it adds the vectors that lock them and the rules that were missing.

## Root cause (live logs, 5502 lookups, 8 lanes)
- 1210 units, 3143 key variants, 1933 extra. Differing components across lanes: frame (args.remap, recorded name) 623 variants, profile (args.codegen) 182, emit/request kind 597, features 29, source edits 95.
- The cross-lane frame split is a crate that is a workspace member in one lane (`ws=.`) and a package-dir path dependency in another (`pkgdir=name-version`); the profile split is `lto=off` and `strip` flags that cannot change an rlib.
- Wrapper path, lane id and checkout/snapshot root are NOT key inputs any more (tool identity, lane token, portable roots); the 0-of-535 figure of worker feedback 15 is the frame/profile split cascading through extern digests, not the roots themselves.

## What KD1a changes
1. `📐️canon`: `canonicalRequestArgumentsV1` (lto=off added for rlib-only unoptimized units, strip dropped for rlib-only units, frame name `.`, relative source spelling), applied by the wrapper after the workspace frame; schema-first policy, en/de, JSON vectors (33 named + 500 generated), independent Python oracle, 4 real-rustc tests (rlib bytes, object code, recorded name).
2. `📊️divergence`: `churn` now reports, per class, how many variants it would collapse (`--language en|de`), oracle-checked (300 generated sets, 102 real rows).
3. Cross-lane/cross-root vectors (`🛣️lanes`): one compile placed in 4 places (2 lanes under one root, 2 other roots, other Cargo homes, wrapper installs incl. `.exe`) through the real chain.

## Measurements
- Live variants 3143 -> 2367 with both rule sets (extra 1933 -> 1157, -40 %); floor with every class equal 1269.
- 4 concurrent real-Cargo requests (build, check, path-dependency workspace, release): 20 -> 15 distinct units; TS equals Python.
- Same compile from 4 places: raw key 15 distinct, portable key 5 distinct (one per unit class), extra over a single place 0; Python oracle agrees (extra 0).

## Proven / not proven
Proven: 17 tests green (canon 5, concurrent 3, rustc 4 against pinned nightly, divergence 4, lanes 2) in an APFS-clone overlay with the Python oracle.
Not proven: the rules through the real wrapper in a live `repo cargo` build (host and target unit of one invocation sharing one key relies on existing single-flight); a fleet restore-rate gain after landing.

## Follow-ups
1. KD1b: emit/request-kind class (597 variants, check restoring from the build key if rmeta proves compatible).
2. Feature unification via merge groups (29 variants).
3. Real-wrapper proof of identical keys inside one invocation; re-measure fleet restore after landing.
4. Source-edit variants (95) are legitimate and stay.

## Update (coordinator round 2)
- KD1a precheck rerun with the 141-character title: `KD1a OK`.
- KD1b (`/Users/ueli/semio-wave-sp/1206/KD1/b`, after KD1a, 3 files): `.cargo/config.toml` gets `[unstable] feature-unification = true` and `[resolver] feature-unification = "workspace"`. Real Cargo 1.99 nightly, a 3-member workspace: `-p a` (feature x) and `-p b` (feature y) compile the shared crate with `{x}` and `{y}` before, with `{x,y}` both after, so 2 units become 1. Test `🧩️features` runs real Cargo against the checkout's own config (skipped if no Cargo), plus a negative control without the config, plus an independent Python model; 2 pass. KD1b precheck: KD1b OK (KD1a OK); queued right after KD1a.
- Emit/request-kind class (597 variants) deliberately NOT staged. Measured with rustc: the rmeta of `--emit=metadata` (check) and of `--emit=metadata,link` (build) are different bytes (2644 vs 2659 bytes, 647 differing), each deterministic, so a check unit cannot be served from the build entry and the unit cache would refuse it as diverged. The only collapse is compiling check requests as build (`link` added), which makes every `repo cargo check` run codegen; that cost is unmeasured, so it needs a measured decision (follow-up KD1c: cost of check-as-build on a real crate vs fleet restore gain).
- Real `repo cargo` proof through the live wrapper (2 lanes) NOT run: the wrapper (`rustc = script.ts`, `rustc-wrapper = repo`, lane env, manifest/snapshot roots) needs the full checkout, and the stage overlay carries only the cache modules; a faithful proof must run after landing with `repo cargo` from two lanes and `--semio-unit-cache churn` before/after. Proof of the key chain stays the in-process one (15 -> 5 distinct keys over 4 places).
