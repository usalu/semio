IMAGE FREED 19046 MiB: rust image .cache/b/r/m now 22 GiB free of 24 GiB (was 182 MiB); a 4 GiB compile can be admitted. Relaunch now.

# Compiler image space, 2026-12-14

## Cause
- The 19 GiB was the reserved default lane `d` (`.cargo/config.toml` static `build-dir = .cache/b/r/m/u/l/d/b`), used by unattributed cargo (the launch). Both collectors (TS `listLanesV1`, Rust `lane_ids`/`list_lanes`) excluded reserved lanes, so no gc, LRU or waiter relief could ever evict it. The dry-run "3654 MiB" was other stores, not the image.
- The waiter's `relieve` goes through the native single-flight collector, which also skipped `d`, so it waited the 1828 s bound and refused.
- `repo cache gc` retire path called `regrowElasticImageOutcomeV1(..., pressed=false)`: "skipped" (not due) shown as "no quiescent turn came". Pressed was never passed for host-below-reserve oversize images.
- Host disk: the 21 GiB rust image file (43.9M blocks) + `.lv.asif` 15 GiB + `/Users/ueli/t/rs14` (another agent's cargo target, 4.7 -> 10 GiB within minutes) account for the drop; host free is now ~30 GiB.

## Step 1 (done)
`repo cache gc --area=cargo-store` (with the fix below) logged `removed idle lane d (18.6 GiB, unused for 1 h)`. No manual deletion. (`repo run repo-cache-reset:cache-regrow-rust` waited >5 min on the memory gate (needs 2304 MB) and was cancelled by me, PID 1869 only; image also grew 21 -> 24 GiB in place meanwhile.)

## Fixes (files)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧹️cache-gc/⌨️command/🟦️.ts`: retire port passes `pressed=oversize(partition)` so a host-pressed oversize image is actually retired (a).
- `.../⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc/🧵️lanes/🟦️.ts`: new pure `defaultLaneReliefV1` + last-resort removal of the idle default lane (not live, no compiler, nothing written for the 15 min grace) when pooled lanes do not cover the need (a, b: the auto-reclaim/`gc` path).
- `.../🏃️process/🦀️cargo/🛤️native/🛤️lanes/🦀️.rs` (`default_lane_idle`) and `.../🗑️unit-hashes/🧹️apply/🦀️.rs` (`list_lanes` includes an idle reserved lane): same rule in the native single-flight collector that a waiting compile's `relieve` calls (b). NOT compiled yet: `repo cargo check` was not run (image just freed; run `repo cargo --store=shared --configuration=prototype -- check -p semio_framework_repo_cargo_lanes` from the crate workspace).
- `.../💾️storage/🧾️ledger/🧬️schema/🔣️.json`: added `quarantine` to the owner enum (another agent's half-written edit blocked every `repo cache gc` with "Closed cache ledger required").
- `🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/💽️volume/🟦️.ts`: `landOverlayVolumeMarkToleratedV1`; marker check/write pass over an EACCES daemon marker (d).

## (d) ~/.lv overlay volume
It IS the overlay volume (APFS ASIF `~/.lv.asif`, mounted nobrowse at `~/.lv`, identity file present). macOS fseventsd created a root-owned 0700 `.fseventsd` at first mount, so reading/writing `.fseventsd/no_log` returned EACCES: the volume was judged "not marked", the mark step threw and every launch printed the notice and fell back to the boot volume. No sudo possible/needed: a denied daemon marker (only `.fseventsd/no_log` / `.metadata_never_index`, only EACCES; identity never) is now treated as satisfied; the volume only keeps the fs-event journal. The language-agnostic fixture `💽️volume/🧪️tests/🔣️markers.json` (existed unused since Dec 11) now drives a test.

## (c) Host disk and overlay lanes
Not collected: `~/.lv/o/3f08` (14 GiB by du, lane from Dec 12) `.snapshot-leases` holders were not inspected within this session; the volume's own lane collection (`repo cache gc`, "Machine bound land-overlays") ran and freed 43 MiB. `~/Library/Caches/semio/state` (10 GiB) and `sourcing-deps-state-01a26856` (12 GiB, root-owned) left untouched. Note `.lv.asif` stays 15 GiB on the host until the volume is trimmed; not done.

## Tests
- `repo test-file` volume tests: 12 pass, 1 fail. The failure is the pre-existing real-volume test whose cleanup `rm` hit EACCES because the eject lagged (my run left a mounted scratch volume at `~/.land-volume-8OdvYw/.lv`; I ejected it and removed the empty literal dirs). The 2 new tests (fixture-driven tolerance, denied `.fseventsd` still marked) pass.
- `host-relief` suite (native `bun test`, `repo` capacity queue was blocked on memory): 10 pass, 0 fail, including the new vectors `defaultLane` in `🧪️tests/🧵️host-relief/🔣️.json` (Python oracle + real-fs collection: removed, compiler keeps it, no need keeps it).

## Open
- Rust change unverified by compile; Rust lane test vectors not added (TS vectors are the shared corpus).
- Gc dry-run of the whole ledger must be re-run once others' edits settle (sealed promotion is flaky, exit 75 while files are half written).
- Overlay lane 3f08 / `.lv.asif` trim, `state` image, root-owned sourcing-deps-state.
