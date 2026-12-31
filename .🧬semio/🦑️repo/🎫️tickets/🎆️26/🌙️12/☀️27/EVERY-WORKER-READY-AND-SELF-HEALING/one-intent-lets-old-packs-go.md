# One intent lets the old packs' deletions out (31 December 2026)

Stage: `~/.local/share/semio/one-intent-lets-old-packs-go-stage`. **HELD**: it changes Rust of the sync. Nothing is landed, published or installed. All packs in the tests are tiny and made up.

## Answer

Yes. One intent (`.git/objects/pack`, maximum = number of old pack files) lets exactly those deletions out; every other deletion stays paused. But the maximum is not a hard total, and the worker side of the live code can delete an old pack too early (two machines did on 30 December).

## Measured (Rust, stage with the change)

Run of 31 December 01:53: 11 of 11 new tests green; then filter `pack retire`: 40 green, 0 red, 1 ignored, exit 0. Test names start with `old_packs_` in `⚙️engine/🧪️tests/📦️old-packs.rs`.

| Question | What happens | Test |
|---|---|---|
| 3. Exact maximum | 9 of 9 old files go out, no note. Pause stays: later rounds, restart, after the intent expired. | `the_intent_lets_exactly…` |
| 4. Round fails before the record is written | The budget is spent all the same: nothing goes out until a restart. | `a_round_that_fails…` |
| 4. Maximum 4 of 9 | `pack-1` goes whole, `pack-2` loses only its `.idx`. Each restart of the hub gives 4 more (4, 4, 1). | `a_smaller_maximum…` |
| 5. have | 9 old files go, new pack stays, 400 notes stay. | `each_kind_of_worker…` |
| 5. lacks | Keeps all old files (`pack-incomplete`) until the new pack is there. | same, and the three lacks tests |
| 5. changed `.pack` | Altered file stays where it is, nothing under `.cache/f/lost`, not published again; the other 8 go. | `each_kind_of_worker…` |
| 5. changed `.idx` | **The worker publishes the altered bytes (1 put, no fault).** The hub takes the file back, sends 8 deletions; the worker keeps all of `pack-1`. | `an_altered_index…` |
| 5. Before the intent arrived, 9 deletions | All applied. | `each_kind_of_worker…` |
| 5. Before the intent arrived, 1002 deletions | None applied, 1002 quarantined. A later intent or a restart releases nothing; one later single deletion of the hub is held too. | `more_deletes_than_the_limit…` |
| 5. pausedpeer (hub already held) | Covered deletions pass, also after the intent expired. | `each_kind_of_worker…` |
| 6. Uncovered pack | Not sent, fault `retire-uncovered` (1). **Once it is in the `retire` list of `semio-packs.json`, the intent lets it out.** | `a_pack_the_new_one_does_not_cover…` |
| Restart, pause file whole | Nothing goes out. | `a_restart_keeps_the_pause…` |
| Restart, pause file missing or cut off | **The pause is gone without a word**: a remainder of 150 deletions goes out. A burst still over the limits is paused again. | same, `a_restart_without_the_pause_file…` |

## Dangers

1. **Live `replacement_held` accepts any other complete pack.** A worker without the new pack loses an old one. This is what a second old pack (`7f7b`) does to `f7b7`.
2. The intent's `maximum` is counted in memory: each restart starts it anew. A failed round spends it.
3. A too small maximum leaves a pack half deleted.
4. The pause file is written without a temporary file; a cut-off file counts as no pause. From reading: `{"version":1,"state":{"latched":{}}}` would stop the daemon with a panic.
5. From reading: the TypeScript engine keeps **no** pause over a restart.
6. The `retire` list alone releases an uncovered pack.

## The proposed change

`replacement_held` now asks: are all object ids of this pack held here without it (complete packs that are not being deleted, or loose objects)? The counting is one function, `packgate::uncovered`, used by the hub's retirement and by the worker. A pack without an index on disk goes; one with an unreadable index stays. One old test got real pack indexes.

Price: an old pack stays on workers for as long as some object of it is in no other pack (for example when the repack dropped unreachable objects), and every follow turn with a waiting deletion reads all indexes (no cache yet, unlike the hub).

## Not proven, not run

- Red of the new tests on live's own sources: queued, see below.
- TypeScript twin `📦️old-packs.ts`: two runs red from the test's own setup (notes written beside a `.git` that is no repository were never published); corrected, then no run finished.
- No third-party check of the pack indexes (no `git` on made-up packs), no other platform, no full test suite, no real store.
