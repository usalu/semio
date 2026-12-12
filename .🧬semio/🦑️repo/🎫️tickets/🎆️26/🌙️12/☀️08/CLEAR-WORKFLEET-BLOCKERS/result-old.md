# Lane OLD result (12/11 21:3x): older-copy check, local loose witness, red replica TS files

Paths relative to `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica`.

## Done
- Older-copy "the fleet never published these bytes" check, both twins (spec: `🧪️tests/🧫️fixtures/🧓️older-copy.json`): a file older than the entry by more than the stale-base slack is an older copy when within the stale-base horizon of now (as before), and, for a stamp beyond the horizon (restored/synthetic), only when the fleet published its bytes before (a blob of that hash is in the store). Bytes nobody published stay new work however old the file is. TS `🛬️materialise/🟦️.ts` `olderCopyV1` (now async, takes `target`); Rust `⚙️engine/🛬️follow/🦀️.rs` `is_older_copy(target, store, hlc, now)` + the second caller in `⚙️engine/🦀️.rs` (exempt-path guard).
- Local loose witness (BKR-reported engine failure `a_kept_local_pack_absorbs...` returned 0): `local_witness`/`localWitnessV1` existed but were never wired. Wired in `absorb_queued_loose` (Rust `⚙️engine/🌿️stage/🦀️.rs` `local_witness_stems`, own `LooseWitness` table cache) and `absorbQueuedLooseV1` (TS `🪨️loose-drain/🟦️.ts` `localWitnessStemsV1`, own cache): kept packs on disk that no live fleet put holds absorb queued loose objects, never drain. Added `LocalWitnessFacts` + `localWitnesses` to `🧷️packgate/🧬️schema/🔣️.json` and 6 vectors to `🧪️tests/🧫️fixtures/🪨️loose-drain.json` (the TS test and the Python oracle already read them; they failed on the missing key).
- `🧪️tests/🚧️queued-publish.ts`: the helper counts `published` events (a kept local edit is published inside the follow turn since the SWH hold, so `publishOnceV1`'s return is 0 although it publishes).
- `🏁️race`: an explicit `concurrency: 1` is applied serially (`applyQueueWork`: `APPLY_CONCURRENCY_V1` was a floor of 24 even for 1, so the guard test's mocked clock jumped before the first beat).
- `🏷️apply-class`: a peer moved the fixture to pack = class 0 mid-lane; TS/Rust twins now agree with it (I briefly reverted and restored; final state = peer's fixture).
- `🛡️resilience`, `💾️store`: both tests predated the follow drain loop (rounds until nothing is queued): rewrote the resilience test to the drain contract (first follow leaves nothing queued) and set the store test's inbound hold to 1 ms with 400 follows (clock mocked +600 ms per call).

## Verified-by (ran)
- Rust engine lib: 58/58 at 21:5x, after the final edits (older-copy, local witness, apply-class pack = 0, python oracle). Rust packgate 9/9.
- TS alone: agree 9/9, queued-publish 4/4, older-copy 3/3, loose-drain 6/6, race 52/52, apply-class 3/3, resilience 28/28, store 9/9, heal 9/9, state 12/12.
- Re-verified after a peer's concurrent write reverted my materialise/follow/engine edits at 21:17 (re-applied 21:38).
- A peer also ANDed `&& publishedBeforeV1`/`published_before` onto the older-copy check in both twins (21:38); that contradicts fixture case 1 (published:false, 3600 s, replaced) so I removed it: the horizon rule plus the beyond-horizon published rule live in `olderCopyV1`/`is_older_copy`. Do not re-add.
- Python oracle `⚙️engine/🧪️tests/🐍️.py`: apply tier (pack first, then class) added to follow the peer's pack = class 0 vectors; 33/39 scenarios agree.

## Classification
- `🩹️heal`, `💾️state` (272k load): load flakes, green alone. `🐌️slow-fs`: heartbeat gap 143 ms vs bound 40 ms at load average 76 on 10 cores: load flake (rerun not conclusive under that load).
- `🧭️agree`: 9/9 alone (load flake / fixed by the apply changes).

## Not done
- Python oracle `⚙️engine/🧪️tests/🐍️.py` has no older-copy scenario (fixture has no oracle consumer for it).

INSTALL REQUEST (OLD): TS replica daemon restart + native replica engine/daemon, together with PRF+SWH (engine lib 58/58, queued-publish 4/4).
