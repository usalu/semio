# 🚀️ Card host: speed, memory, preflight

## Audit verification

| # | Claim | Verdict |
|---|---|---|
| a | pending job dropped on each size change | real |
| b | pending jobs never evicted or counted | real |
| c | grey cross after 8 turns, `CARD_TURN_LIMIT` unused | dropped: the 8-turn path is the unmounted `canvas_layers`, and the limit is used. Real on `LayoutRenderWork`: nothing was published until every card finished |
| d | cards re-serialised and URLs copied each render; JSON re-parsed | first half real; the re-parse exists only on the unmounted `canvas_layers` path and is dropped |
| e | URL cloned, links scanned per card | real |
| f | images counted at 3 bytes per pixel | wrong: `pixels.len() * 3` overcounted threefold. Real: encoded URLs not counted, walk on every advance |
| g | partial PNG re-encoded per turn | real |
| h | preview clamped at 16 px/unit | real |
| i | preflight only sees drawn cards | real |
| j | damaged data URL reported as unlinked | real |
| k | node or PNG failures vanish | real |

## Done

- Host (a, b, d, f, g, h, j, k): one preview job per card runs to its end and is lent scaled; running jobs counted
  (`CardJob::bytes`, image and model), queued beyond 256 MiB, swept after 8 passes; canvas nodes cached per drawing and
  placement; running byte totals; unchanged partials keep their encoding; preview raster side at most 4096 px; `card.asset-broken`,
  `card.picture`, `card.geometry` issues.
- Scene (c, e): `CardLinks` index, linked data shared across cards and renders; 32 job turns per render, then partials are
  published and `mounted_ui_refresh_pending` asks for the next render (small edit in `🕹️layout-play-app`).
- Preflight (i): 16 job turns per run, `card.checking` with progress, findings kept after eviction.

## Verified

| What | Result |
|---|---|
| `card-host-tests.sh` (3 new laws failed before the change) | 18 passed, 0 failed |
| `card-tests.sh 🖼️image 🧊️model` | contract 7, image 12, model 12 passed |
| `card-tests.sh 🔷️shape` | 2 passed |

Benchmark `card-drag-bench.sh <before-host> <host>`: the per-card calls of `LayoutRenderWork` (advance, view_layers, join)
while one of 200 cards is dragged, `rustc -O`, PNG stubbed at 150 kB, Apple silicon. Three runs at load average 17-20:

| Page | before, ms per step | after, ms per step |
|---|---|---|
| 200 shape cards | 1.35 - 1.74 | 0.07 - 0.10 |
| 180 shapes, 20 pictures (4.2 MB scene) | 1.74 - 4.23 | 0.24 - 0.44 |

An earlier run during a heavier build measured 31 / 42 before and 0.27 / 5.3 after: absolute values move with load.
Not covered: display-list construction (where e saves its URL copies), other layers, chunk and output assembly of the
render work, transport, painting. The scene string is still assembled whole, so a render stays O(scene bytes) in copies.

## Open at close-out

- Cargo has not finished for the final state: the queued `check --tests` of engine, editor panels and editor was cancelled
  while waiting for a lane. Another lane's `check --lib` log showed no error or warning in card or layout files up to
  where it was read.
- Written, never run (need cargo): the laws in `🎬️scene/🃏️cards/🧪️tests`, `🖼️render-work/🧪️tests` (turn budget over
  refreshes), `🚦️preflight/🧪️tests/🔬️unit` and the `CardJob::bytes` law in the image card.
- `card-tests.sh 🖼️image 🧊️model` ran before that image law and before the `size_of` lint fix in `🖍️drawing`.
- Repaint of a pending card through `mounted_ui_refresh_pending` in `🕹️layout-play-app` is not verified in a running app.
- When `canvas_layers` is deleted, delete `scene::cards::layers` and `SYNCHRONOUS_TURNS` with it.

## Tests that matter

`card-host-tests.sh` (18/0 on the final host): resize progress, unchanged partial encoded once, preview resolution,
pending bound and sweep, byte accounting, one serialisation per drag step among 200 cards, encode and geometry issues,
damaged source, findings after eviction.
