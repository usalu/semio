# 📬️ Refused edits are told (stage, 31 December 2026)

Stage `~/.local/share/semio/refused-edits-are-told-stage` (8 files), extending `🧩️not-live`. Switch `🎚️switch/🔣️.json` is `off`. Nothing was sent; live was not edited.

## What it does

- Second source: every `origins/*/conflicts.json`, read when its mtime changed, past a cursor per file. `held-stale.jsonl` stays the first source, unchanged.
- A row is judged from 3 minutes to 24 hours: not told when live holds the text, any journal has a put of it, or its author published the path again. Ticket output, `.git/` and `.claude/scheduled_tasks.lock` are left out.
- **Compared as tokens** (strings whole; spaces, line breaks and commas before a closing bracket ignored): the number on a row is the lines holding tokens the author added that live does not hold at that place. None: not told.
- **Already on its way:** a row is left out only when the text a hub stage (younger than 24 hours) holds for that path contains all the added tokens, compared as against live; the note says how many. A stage that has the path and lacks them does not count. One that holds part of them: the row is told with the smaller number and `being worked on in <stage>, but N lines are missing there too`. Left out: `CHECK-ONLY` stages, stages named in capitals, the pass's own `refused-*`. A hidden row stays pending and is judged again as soon as that stage's file changes or goes; a machine with nothing else gets no note.
- Before judging, the text is copied to `~/.local/share/semio/refused-texts/<sha256>` and checked by its sum (also in `observe`).
- One note per author and pass: a head of three sentences in English and in German (the language of a session is not known to the sender today), then the rows once. Up to 20 rows and 8,192 characters. No blocker.
- A file lacking only 1 or 2 lines gets no row: its bare path stands in one line at the end, outside the 20 rows, at most 20 paths and then `and N more` (those wait for the next note). A note of that line alone is sent.
- Clean merge over a **recorded** base: laid as `refused-<author>-<sum>-stage`. Never over a guessed base. The warning that a clean merge can drop the other side's lines now stands in that row.
- `observe` sends nothing, lays nothing, keeps no cursor; it logs to `🗑️generated/refused/<hub>.jsonl`.

## Files (below `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/`)

Changed: `🧩️not-live/🟦️.ts`, `📖️texts/🔣️.json`, `🧬️schema/🔣️.json`, `🔁️replica/🔀️merge/🟦️.ts`. New: `🧩️not-live/🔁️replaced/🟦️.ts`, `🎚️switch/🔣️.json`, `🧪️tests/🔁️replaced.test.ts`, `🧪️tests/🔁️replaced.py`, `🧫️fixtures/🔁️replaced/🔣️.json`.

- Landing: `stage-reach.py` says STOP (class worktree) and 3 landing steps. The sidecar is not touched.
- `🔀️merge/🟦️.ts` gets `matchedLinesV1`, word for word as in the pending `next-binary-counter-stage`, so the two do not differ.
- `🧩️not-live/🟦️.ts` also carries the two lines of `stream-decoding-stage`. `self-check-catalogues-stage` changes the form of the texts file (marked not for landing) and will need a rebase.

## Dry try on the real store (measured, `tell` with a fake message port, scratch root, stages of the hub read where they are)

- Of the 27 rows of the first try: **10 are told**, 5 are held in full by a stage, 8 lack nothing as tokens, 4 are on live.
- **2 machines, 10 files** told (g1-m10 4, g1-m21 6): 6 with a row, 4 only as a path. No row has a recorded base, so no stage was laid on real data.
- Stages that hide something: `m10-refused-world3d-draw-stage` 2, `gltf-editor-compiles-stage` 2, `solid-cut-whole-stage` 1.
- A stage withdrawn only by a note (as `m10-wave-mend-stage` was, in `light-turns/order`) is not known to the pass: it counts for the lines its text holds. Withdrawn folders renamed to `...-WITHDRAWN-do-not-land` are not read.

| Pass | Time (wall) | Processor | Peak memory |
|---|---|---|---|
| Empty bun | 0.24 s | | 23 to 27 MB |
| Everything new | 3.7 to 8 s | 1.3 to 1.7 s | 85 to 110 MB |
| Nothing new | 0.1 to 0.8 s | 0.06 to 0.15 s | 41 to 53 MB |

- **Bound of the first pass: 100 MB peak on the hub** (the coordinating session accepted 85 MB). Measured: 85 to 110 MB, so single runs are above the bound; the last one took 102 MB. Later passes are far below.

## The note of g1-m21, word for word

```text
5 of your edits: replaced because another machine changed the same file, and never sent. Compare your text, at the address in its row, with live before your next save of that file. Nothing is landed by itself.
1 more are being merged on the hub, nothing to do.
5 deiner Änderungen: ersetzt, weil eine andere Maschine dieselbe Datei geändert hat, und nie gesendet. Vergleiche deinen Text an der Adresse in seiner Zeile mit live, bevor du diese Datei das nächste Mal speicherst. Von selbst wird nichts gelandet.
1 weitere werden auf dem Hub zusammengeführt, nichts zu tun.
🧰️framework/🔨️modules/🖱️ui/🧪️tests/🧫️fixtures/🖼️icon-render-camera/🔭️frustum.json
 live: g1-m15 · 2026-12-30T14:00Z · f419beb1 > 05939f0c · lacking/fehlen: at most/höchstens 66 · merge/Zusammenführung: no recorded base/keine festgehaltene Ausgangsfassung · v1/blobs/f4/f419beb1bc579b220c4e15b25377da44eced76c7513f160a1a45e9ececd76928
🧰️framework/🔨️modules/🖱️ui/🎬️scene/📐️math/🧊️brep/🍩️torus/🟦️.ts
 live: g1-m16 · 2026-12-30T11:55Z · 2546bff6 > b3832904 · lacking/fehlen: at most/höchstens 40 · merge/Zusammenführung: no recorded base/keine festgehaltene Ausgangsfassung · v1/blobs/25/2546bff6bd32da975b947b52792286dd532516b431457f5a70b121111d381861
🧰️framework/🔨️modules/🖱️ui/🎬️scene/📐️math/🧊️brep/🍩️torus/🟦️.test.ts
 live: g1-m16 · 2026-12-30T11:53Z · b117bdc4 > 5b70c9e5 · lacking/fehlen: at most/höchstens 27 · merge/Zusammenführung: no recorded base/keine festgehaltene Ausgangsfassung · v1/blobs/b1/b117bdc42c5b24e896e756f9d1686a31bad1b2b9895130048562aa409dc8dd43
🧰️framework/🔨️modules/🖱️ui/🎬️scene/📐️math/🧊️brep/🍩️torus/cases.json
 live: g1-m16 · 2026-12-30T11:52Z · 730238f6 > 02bbffa5 · lacking/fehlen: at most/höchstens 8 · merge/Zusammenführung: no recorded base/keine festgehaltene Ausgangsfassung · v1/blobs/73/730238f655f00873697a63a9f61df1bd974b2e1274f7530ac4f9750726f81257
🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/📮️hub-outbox/🧪️tests/🧫️fixtures/scoped-discard.json
 live: g1-m15 · 2026-12-30T14:47Z · 63ca370c > 7f2989d8 · lacking/fehlen: at most/höchstens 3 · merge/Zusammenführung: no recorded base/keine festgehaltene Ausgangsfassung · v1/blobs/63/63ca370cf85b6b9db33a6eeec3efec5511384e5571a359fdd6eb7d83bb249da9
1 or 2 lines may be missing in/vielleicht fehlen 1 oder 2 Zeilen in: 🌎️hub/🧩️compositions/🔊️acoustic/🧩️component/📦️room-exchange.rs
```

## The note of g1-m10, word for word

```text
1 of your edits: replaced because another machine changed the same file, and never sent. Compare your text, at the address in its row, with live before your next save of that file. Nothing is landed by itself.
4 more are being merged on the hub, nothing to do.
1 deiner Änderungen: ersetzt, weil eine andere Maschine dieselbe Datei geändert hat, und nie gesendet. Vergleiche deinen Text an der Adresse in seiner Zeile mit live, bevor du diese Datei das nächste Mal speicherst. Von selbst wird nichts gelandet.
4 weitere werden auf dem Hub zusammengeführt, nichts zu tun.
🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🧱️instance-layers/🧊️instance-node/🟦️.tsx
 live: g1-m21 · 2026-12-31T03:19Z · 781812c7 > 22298f5b · lacking/fehlen: at most/höchstens 6 · merge/Zusammenführung: no recorded base/keine festgehaltene Ausgangsfassung · v1/blobs/78/781812c76b8184a93a8600ed7cfc7be4e82eb9f7d2294d7bc32ddea6014660c8 · being worked on in m10-refused-world3d-draw-stage, but 6 lines are missing there too/in Arbeit in m10-refused-world3d-draw-stage, aber auch dort fehlen 6 Zeilen
1 or 2 lines may be missing in/vielleicht fehlen 1 oder 2 Zeilen in: ✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🚪️io/📝️text/📸️snapshot/🔣️json/🟦️.ts, 🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/🖍️draw/🔧️pipeline/🏭️factory/🏗️pipeline-resources-construction/🦀️.rs, 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🧪️tests/🎨️gltf-material/🟦️.test.ts
```

## Does the hold guard of the hub still work? (measured by `hold-replay.py`)

The guard (`stale_writer_holds`) holds a put whose named base is an older content of the path and not the head, when the head is at least 900 s older. It does not look at content, and a put **without** a base is held only when it republishes an older content. The replay takes a path's history from the journals in the store, so it approximates the hub's ring.

| Window | Puts of others than the hub | Should have been held, was accepted | Held |
|---|---|---|---|
| 30 Dec 18:00 to 20:00 (control) | 1884 | 2 (g1-m16 19:12, g1-m21 19:40) | 4, the same 4 as in the ledger |
| 31 Dec 04:00 to 05:00 | 330 | 0 | 0 |
| 30 Dec 20:23 to 31 Dec 05:00 | 2632 | 0 | 0 |

- **No put that the rule should have held arrived since 20:23.** The silence of `held-stale.jsonl` is no sign of a broken guard. It is also no proof that the guard works since the restart: there was no case to try it on.
- The control shows 2 accepted before the restart that the replay would have held. Why is not known (perhaps the ring of the hub did not know the base).
- 04:00 to 05:00: 16 puts came without a base over other content; 10 lack lines of the head, all from g1-m10 (over g1-m16 4, g1-m21 3, g1-m07 2, g1-server 1). Since 20:23: 47 without a base, 33 lacking lines. By its design the guard holds none of these. 2 puts on an older base came within the 900 s (lacking lines, accepted by design). 38 of the hour's puts had no earlier event in the journals and could not be judged.

## Tests

Queued through `light-keeper.py`: job `refused-edits-are-told-stage-2c50a425-1798693046`, sum of the stage `2c50a425fd04b884`. **Not run** when this was written. No result, neither green nor red. The earlier job `1b31503c` was taken out.

## Not run

- No type check, no compile, no would-promote, no `tests-only` red run of this stage.
- No real message; `tell` never ran against the agent mesh.
- Laying a stage from real data (no row had a recorded base); only by the fake test.
- Windows and Linux.

## Scripts

`refused-told-dry.ts`, `hold-replay.py` (this folder).
