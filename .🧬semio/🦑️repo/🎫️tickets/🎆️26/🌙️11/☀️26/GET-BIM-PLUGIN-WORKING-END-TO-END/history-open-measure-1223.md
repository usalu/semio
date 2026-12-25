# Opening long histories: measuring laws (2026-12-23)

Patch: `history-open-measure-1223.patch` (step 1 of `design-history-capacity-1223.md`, section 4; baseline for section 6, measure 1 and part of 2). Tests only. No constant and no production code changes.

**State: written by reading. Not compiled, nothing measured.** What ran: the Python reference against the fixture (3 sizes agree), `rustfmt` as a parse check of both Rust files, `patch -p1 --dry-run` on live, and a dry run of `live-base/history-id-check-live-1223.patch` on top of it (no failed hunk, offset or fuzz). No CR bytes.

## Run

```
repo cargo --lang=en --store=shared --configuration=prototype -- test --locked -p semio-os-history -p semio-plugin-tests-11-2 history_open_measure -- --ignored --nocapture --test-threads=1
python3 -I "🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/📜️history/🧪️tests/🔬️unit/📏️open-measure/🐍️.py"
```

**Before the first run:** live `🔬️plugin-runtime-plugin-builder-contract-part-6/🦀️.rs` includes `📥️document-load-undo/🦀️.rs`, which is not in the live tree (`live-base/gaps.md`, owed by g1-m14). Until it lands, `semio-plugin-tests-11-2` cannot compile; run with `-p semio-os-history` alone.

## What is measured

Fixture (language-agnostic): H`/🧪️tests/🔬️unit/📏️open-measure/🧫️fixtures/🔣️.json`, H = `🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/📜️history`. One operation per edit, so one causal identity per edit.

| Edits | Whole open (expected) | id check steps of today's scan |
| --- | --- | --- |
| 2,000 | ready | 2,001,000 |
| 8,000 | ready (cap 8,192) | 32,004,000 |
| 20,000 | **refused**: only the parts below the refusal are measured, and the output says so | 200,010,000 (decode alone succeeds) |

| Test | Phases | Numbers per phase |
| --- | --- | --- |
| `history_open_measure_of_the_retained_decode_by_phase` (`semio-os-history`) | frames and digests, dictionary, records and framing, id text, id check, publication, hand-over | granted steps (exact), time, most live heap, B per edit, growth exponent |
| `history_open_measure_of_the_whole_archive_load_by_phase` (`semio-plugin-tests-11-2`) | admission, history (id check, other), every hydration phase by name, load phases | turns, original work units, time, most heap, B per archive byte |

`memory.size` is printed only on wasm; no runner for these tests in a guest exists here.

## Asserted

Growth is the exponent `ln(b/a) / ln(n_b/n_a)`: linear at most 1.25, quadratic at least 1.75.

- Decode: every phase linear except the id check, which is quadratic; its step count matches the reference within 2 per edit.
- Whole open, 2,000 to 8,000: work of the id check quadratic; work of everything after the history decode linear.
- 2,000 and 8,000 open; 20,000 does not.

When a fix lands, edit the fixture in the same change: id check to `linear` (with `history-id-check`), 20,000 to `ready` and `causalCapacity` (with the identity table). `idCheckSteps` then stops being checked.

## What each number decides

| Number | Decides |
| --- | --- |
| id check steps and time, share of the decode | whether `history-id-check` (step 2) is urgent, and afterwards whether it removed the square |
| time exponent of a phase whose step or work exponent is about 1 | an uncharged square (causal seed, replay lists, ledger seeks: rows 1-6, 9, 14 of the design): work units do not see these, only time does |
| time per hydration phase at 8,000 | the order of steps 4 and 5: which square is fixed first |
| time of the largest phase divided by its turns | whether a turn stays short enough to show progress and cancel (measure 3 is **not** covered: no edit on an open document) |
| heap B per archive byte, largest row | the factor of the memory check at `Begin` (`large-documents-1223.md`, decision 6); native, the guest differs |
| heap B per edit in the decode | how far 80 MiB of archive or 512 MiB of guest reaches, so the fold trigger |
| refusal message and last phase at 20,000 | which wall comes first: the causal seed (expected) or the replay wait at about 11,900 edits |

## Not covered

- 100,000 ids and 10⁶ for the table (measure 1): the table does not exist yet.
- Hostile files (measure 4) and real BIM and energy documents (measure 5).
- The saved history head: these pairs carry none, as browser saves do today.
- Browser paged ingress: the whole-archive admission is used, timed as one row without work units.

## Look at first if it fails

1. `openTurnWork` (16,384): if the load stands still, some step needs more fuel than one turn; raise it in the fixture. Phase attribution is per turn, so at most this much work lands in the neighbouring row.
2. At 20,000 the rows print before the app is closed; a close that fails after the refusal does not lose them.
3. The builds are unoptimised: compare times with each other, not with the product. The 20,000 rows take 200 million decode steps each; duration unknown.
4. `history-id-check` brings its own measuring tests (`…measures…`); they do not collide with these. Its identity-index one can be dropped in favour of these once both are in.
