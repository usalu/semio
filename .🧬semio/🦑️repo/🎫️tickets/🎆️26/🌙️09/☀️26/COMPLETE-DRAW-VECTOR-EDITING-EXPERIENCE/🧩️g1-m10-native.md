
## Update 23 Dec 23:40: ready to compile (not compiled)

### Not proven, open

- Nothing below is compiled or run; the edited Rust files only parse.
- `unpublished` protects only outside a rebaseline marker: an ordered or lifted rebaseline still sets back and keeps under `lost/` (five existing engine tests require it).
- The protection is on the apply side of the Rust engine; the TypeScript replica does not have it, nor the new findings' emission.
- "A failed seal read is not 'not there'": not changed. The tree's `SealRecheck` asks again while unsealed, which covers it in effect.
- Why the last native attempts stalled is still unknown.

### In the tree

1. `publish_window`: every vanished path in one batch (main, walk); hot tier publishes no deletes.
2. New files: a never-written store is readable (patch part 3); git is asked only about the paths in question and the 10 s window starts at the first check (already there, now tested).
3. Unpublished content is never replaced outside a rebaseline: kept, peer put held (`unpublished-kept`), three-way merge over the applied base.
4. While publishing waits, the paths stay queued; `publish-blocked` says `unsealed` at once, else the ground after 10 quiet minutes.

### Build order and cost

1. Replica tests first: `🗑️generated/replica-tests.sh <log>` (one job). Last run: about 10 minutes, compile 6 min 44 s. Peak memory not recorded.
2. Then `native`: earlier attempts peaked at 2.5 to 3.9 GB and ran 16 to 32 minutes before failing; a successful run has not been observed on this machine. It needs 4.25 GiB free in the compiler image.
3. Then release `native` for g1-m10 in `✋️holds/🔣️holds.json`, and only after your word activate.

### Before the start

- Back up the unpublished files; sync stays off.
- Merge the two lockfiles with `merge-lock.py` onto g1-m17's version.
- Run the seal lookup for the new binary; start quiet; read `publishGround` with sync off; then compare; off again at once if not clean.
- Way back: see (c) above.

## Before sync goes on again: the IFC catalog (24 Dec)

- 72 files restored here under `🏗️ifc/…/📚️catalog/🧩️components` are not our edits. Their content equals the base of g1-m15's deletion of 24 Dec 00:02, so a catch-up removes them again, correctly by the replica's rules.
- First obtain g1-m15's other half (the three catalog `Cargo.toml` and `data.rs`, written 23 Dec 07:48, in no journal): published by g1-m15, or fetched over the mesh. Then the removal is harmless.
- If that half cannot be obtained, the alternative is to publish the 72 and the 35 workspace member lines back from here, which overrides g1-m15: the coordinator's decision. Sync stays off until one of the two is done.
