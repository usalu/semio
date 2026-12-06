ready to land: FS2a (11 files, no after) and FS2b (18 files, after FS2a and FS1); queued, precheck prints OK for both. Rust half of FS2a is unproven (see Left).

# FS2 (12/05): the store's cap follows the volume, and a full store says why

## 1. Sizing (FS2a)
- Before: the cap in force was `min(proportional, store + free - reserve)`. The cache-host proportional cap is the role floor (4 + 2x16 + 24 = 60 GiB) however small the volume, and the hard term only bit once free had fallen to the reserve. On the 83 GiB volume (61 GiB store, about 12 GiB of land overlays and spools, 9.9 GiB reserve) the cap sat on the reserve line and nothing collected earlier.
- After (`casVolumeCapBytesV1` in `🗄️cas/🌡️partition`): `floor((total - reserve(role) - tenants) x highWatermark)`, aligned down, never below `minimumCapBytes`; the cap in force is `min(proportional, volume cap)`, so the configured cap is only an upper bound. `tenants` (`casTenantBytesV1`) is every byte of the volume the store's objects do not hold, observed as `total - free - store` from the existing partition measurement, so an overlay that grows or goes is counted at once; no constant, no walk.
- Live host, same inputs: cap 60 GiB -> 54.75 GiB, below the 61 GiB held, so the store collects while the reserve still holds (collection starts at 90 % of the cap, frees to 75 %). A growing-tenant test shows the first non-allow decision more than 8 GiB above the reserve (the old bound waited until 4 GiB).
- Same formula in the status projection (`🗄️cas/📋️status/🦀️.rs`) with the shared fixture and expected texts updated (host-store 16 -> 14.25 GiB), and in the capacity oracle `🐍️capacity.py` (215 of 1282 frozen vectors changed).
- Tests first: new `🧪️tests/🧱️volume-cap` (231 vectors, independent Python oracle `🐍️.py`, frozen expected `[cap, tenants]`, effective = min(proportional, volume), configured cap upper bound, growing-tenant decision test). Red first: missing export; green after. Existing tests that encoded `cap = store + free - reserve` were moved to the new rule (cap tests, 926 GiB assertions, blob-bound upload-demand case).

## 2. Typed full cause (FS2b)
- Schema (`🗄️cas/🧬️schema`): `FullCause`, `SweepLast`, `SweepRunning`.
- Sweep telemetry (`🗄️cas/📡️sweep-telemetry`): `collectCasV1` now wraps the run: `v1/sweep/<pid>.running.json` with a beat while it works (removed however it ends, stale after `lockStaleMs`) and `v1/sweep/last.json` when it finished (freed bytes, sweepable bytes, last completed collection). Dry runs and locked runs publish nothing; publishing never fails the work. The collector file is FS1's tree plus the wrapper (base is the live hash).
- Cause (`🗄️cas/🈵️full-cause`): bound = `reserve` when free minus the write is below the reserve, else the lower of volume cap and proportional cap (`volume` or `cap`); bytes over; sweepable bytes of the last sweep; time of the last completed collection; forecast `after-sweep` while a sweep runs, else `no-sweep`.
- Wire: the 507 detail starts with `[store-full {json}]` (before the 512-char cut), then the old bilingual prose. The content client hands the reason to the refusal hook; the offload memo keeps the cause, so the 30 s memo path names it too (`Content store answered 507 (memo) [store-full ...]`). The land gate parses it and prints `landStoreFullNoticeV1` in the language of the run, e.g. en: `fleet store is full (free-space reserve: 1.5 GiB over; 46.4 GiB sweepable; last collection 2026-12-05 05:00 UTC); room expected after the running sweep; ...`; de analogous (`Platz nach dem laufenden Sweep erwartet`, `kein Sweep läuft`). A refusal without a cause (store not measured yet, client-side reserve text) keeps the short untyped notice.
- The land test that forbade store text is changed, not dropped: it now asserts the typed, translated cause in en and de, forbids the store's prose (`21.57`, `cap in force`), the local `ran` record, no failed gate, schema validity, and the untyped fallback.
- Tests: `🈵️full-cause` (217 vectors, Python oracle, schema-shape check, marker round trip), `📡️sweep-telemetry` (7: running/beat/stale, last record, partial keeps completion time, dry/locked/throw, unwritable store, real collector), `🈵️capacity-cause` (server detail), `🈵️store-refusal` (client hook, memo, foreign key). Land test red before the gate change (`Expected to contain: "free-space reserve"`), green after.

## 3. Proof (one overlay `~/.l/3f08/boot-FS2`, nice 15, transpiler cache off, direct bun `--timeout 120000`, pinned python 3.14.4; overlay and baseline clone deleted)
- Final run: cas 77 -> 76 pass + new suites: 136 pass, 1 fail (hosted remote cache port test, fails identically on baseline). FS1 sweep-progress and guard suites on top: 5 pass.
- Land test file: only "type error ... real compiler" fails (overlay has no `node_modules/typescript`).
- Wider sweep (cas + remote-cache + offload store/refusal): every other failure also fails on a baseline clone with the live files (pressure-relief x2 = FX5c, graph-class x2, watermark stale lock, status-contract/cas-recovery/test-file command rows = protobuf/ajv/env); two timing failures under load pass alone. Only `host-store` (cas status) was mine; fixed.
- Stage-restricted `tsc` over the 18 TS files: 0 errors in them; the one remaining error is the known clone-only storybook import (FX5).

## Left
- `cargo test -p semio-framework-repo-cas-status` was not run (no workspace in the overlay, 20 min budget under load 50). The Rust change is one expression; its arithmetic was checked in a standalone `rustc` snippet on the host-store row (15,300,820,992 = the TS and fixture value). The land rust gate will run it; if it fails, FS2a alone is held, FS2b does not need it.
- The existing 507 detail is still computed from a census at most one minute old and telemetry at most 5 s old; the first refusal after a server start has no cause (not measured yet) and gets the untyped notice.
- `tenants` is observed, not listed: the declared tenants (`cas/l` overlays, `unit-spools`, `remote-cache`) are not named in the cause. A per-tenant breakdown would need a walk of 10 GiB of clones; not worth it.
- FS1's one-off relief (`repo cache cas gc --unreferenced`) is still the way to empty the store now; FS2a then keeps it from refilling to the reserve.

## Stages
- FS2a (11 files): partition, cap tests + oracle + vectors, volume-cap test dir (3), blob-bound test, status Rust + fixture + expected texts.
- FS2b (18 files, after FS2a, FS1): schema, sweep telemetry, full cause, collector, server, store-refusal, offload, content, land gates, land texts (json, ts), land test, four new test dirs.

## 4. Proof gap closed (12/05 08:5x)
- Stage metadata: both `stage.json` were stale (FS2a listed 7 of 11 bases, no `base/` blobs); regenerated, precheck now prints OK for FS2a and FS2b.
- Cargo: `cargo test -p semio-framework-repo-cas-status` on the FS2a overlay, pinned nightly-2026-07-20, private target dir, `CARGO_BUILD_RUSTC` set, empty wrapper, nice 15: 3/3 pass (incl. `shared_status_cases` on the new fixture). `repo stage cargo` itself died in its disk-freeing step (3289 s, no test run).
- GVF1: FS2b is now `after FS2a,FS1,GVF1`; its land texts/gates/tests files are based on GVF1's tree (tests import line moved away from GVF1's flow-import edit so the 3-way merge is clean against live+GVF1).
- Chain overlay FS1 -> FS2a -> GVF1 -> FS2b (each file merged onto current live): tsc restricted to the 22 chain .ts files: 0 errors. Bun (timeout 120 s, pinned python 3.14.4): 8 FS2 test files, 180 pass, 2 fail. The 2 fails (pressure-relief "fresh guard reuses ..." and land "real compiler") fail identically without my changes (env: overlay lacks typescript / memory pressure).
- Flight log: GR2/s1 title was 234 chars (ST1 `--flight` would throw); coordinator confirmed it left the train, trimmed.
