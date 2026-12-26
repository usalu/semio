# Reopening a document with 60 strokes (2026-12-25, page 6189, core d5486ddd…)

Headless Chrome 159, 512×512 layer, one recording at a time, names from `diagnose-x/function-names-00-12.txt`.

| Case | Editor visible | Document fully drawn |
| --- | ---: | ---: |
| Empty storage | 1.7 s | 2.6 s |
| 60 brush strokes (history "Check In [61]") | 2.3 s | 8.6 s |
| Same, plus 4 erases, 1 dot, 8 undos, 8 redos sent | 1.4 s | 5.6 s |

The 2.5 minutes of `site-slow-redraw-steps-2026-12-25.md` (first 6179 build) did not reproduce. Not checked which change or which browser condition explains the difference.

## The 60-stroke run: busy time of the plugin worker, about 6.1 s of 19.4 s recorded

| Part | about |
| --- | ---: |
| Live-cleanup maintenance ladder, all of it | 3.6 s |
| – of that, store replacement (archive load) | 1.55 s |
| – – of that, replaying the history (`ArtifactStoreReplayInitializer::fold`) | 1.1 s |
| – of that, ladder and budget bookkeeping | 2.1 s |
| Other turns (rendering, publishing, glue) | 2.4 s |
| SHA-256 of the layer (inside the replay) | 0.59 s |

After the document is drawn all workers are idle (two 20 s recordings).

## Answers

- Stroke painting itself is below 1 % of the profile. Replay does not re-render per stroke in a way that matters.
- The composite is not built after every stroke: the page draws it once ("Rendering image", about 0.2 s).
- History is replayed before anything is shown. Showing a stored snapshot first would save at most about 1.1 s here. That is a change in the shared store initialization, not in raster.
- Under 3 s is not reachable from the raster side: an empty page already needs 2.6 s.

## Small finding, not changed

Applying a pixel region hashes the whole new layer twice: `repaint_canvas::filed` (asset key) and `mint_raster_image_child` (child id), 0.28 s each in this run. Deriving the child id from the key would save one of them, but the generic asset write path cannot assume that a key is the digest of its image. Left as is.

# Merge down, two imported 700×700 layers (same page and browser)

Merge down takes about 25 s from click to the finished picture; the progress counter rises from 128 (3 s) to 896 units (24 s), then "Rendering image" for 0.5 s. One run, one worker sampled every 1 ms.

| Share | What |
| ---: | --- |
| about 0.85 s of 25 s | `ErasedToolJob::step`, everything done to the pixels |
| about 30 % of the longest busy stretch (3.0 s) | reading the host clock (`Instant::elapsed` → `default_clock_us` → `_lowerImportBackwardsCompat`) |
| most of the rest | typed-operation publication, worker driving and budget bookkeeping (shared framework) |

- Same picture as the import profile (`import-cpu-profile-2026-12-24.md`): making the merge itself faster cannot help much; fewer and larger drive steps can.
- The `cabiLower` shortcut for `wasi:clocks/monotonic-clock#now` measured there does not appear to be in this page: the clock still goes through `_lowerImportBackwardsCompat`.
- The 1.1 s turn is not identified: sampling shows uninterrupted busy stretches of up to 3.0 s under the profiler, which may hold several turns. It needs turn boundaries from the host.
