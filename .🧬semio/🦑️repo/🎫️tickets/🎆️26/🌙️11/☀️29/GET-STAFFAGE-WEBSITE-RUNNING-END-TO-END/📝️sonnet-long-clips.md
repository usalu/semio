# Long clips: memory of the model export, keys instead of frames

Ticket GET-STAFFAGE-WEBSITE-RUNNING-END-TO-END (open). Scratch and scripts: `🧰️sonnet-long-clips/`. Measured on this Mac under `repo capacity run` (gate.py, grant 2000 MB, kill at 1.2 x grant, footprint of the whole process tree sampled every second).

## 1. Cause (measured before the change)

The memory went into the sampling stage, not into the writers or the validators.

| Stage (electric-kettle `boil`, 3001 frames) | Memory |
|---|---|
| evaluated states kept for every frame | 8.9 KB per frame |
| thermal field per frame | 3.0 KB per frame |
| solved structure result per frame (forces, JSON) | about 50 KB per frame |
| `modelOfAsset` document, live after sampling | 181 to 215 MB (60 to 72 KB per frame) |
| `modelOfAsset` peak RSS | 870 to 884 MB (about 290 KB per frame: 12 fragments of FrameData per frame, plus the kept instants, plus one copy of the time vector in every channel) |
| JSON.stringify | +18.7 MB (text 9.3 MB) |
| JSON.parse | +5.6 MB, 8 ms |
| validateModel | +0.8 MB, 17 ms, 0 issues |
| Ajv | +8.6 MB, 44 ms |
| `writeFbxDetailed` | RSS 181 MB, FBX 0.2 MB |

patio-heater `ignite-and-warm-up` at 2 fps (1801 frames): live 175 MB (97.5 KB per frame), peak RSS 803 MB (446 KB per frame, so about 6 GB at 13501 frames; the lane saw 7.3 GB). JSON.parse, validateModel, Ajv and the writers stay below 2 percent of the peak. The blame is: every evaluated frame (state, thermal field, solved structure) was kept in `Instants`, then FrameData of every scale and mode was built for every frame, and every channel repeated the full time vector.

## 2. What changed

Schema first (`🧰️framework/🔨️modules/🧊️3d/🗿️model/🧬️schema/🔣️.json` and `🟦️.ts`): `Animation` has `times` (the time table, every key time once) and `tracks`; a `Track` has `target`, `interpolation`, `cycleTranslation?`, `keys` (indices into `times`, strictly increasing) and `values`. `Channel` and `channels` are gone everywhere; no second format, no compatibility layer.

One reduction, one function (`🗿️model/🎞️keys/🟦️.ts`, exported from the kernel): a streaming swing filter (`keySink`, `trackSink`, `tabulate`, `evaluateTrack`, `trackTimes`, `reduceKeys`). A key is kept only where linear interpolation of the neighbours would miss the existing export tolerance (`KEY_TOLERANCE`: 1e-9 for translation and scale, 1e-9 rad for rotations, 1e-6 for colours; half of it is spent by the reduction, half reserved for rounding). Rotations are measured as angles on the short way (`q` and `-q` alike) and no turn over more than one frame exceeds `MAX_KEY_ARC_RAD` (15 degrees). Step tracks keep a key where the value leaves the held one. Tracks that never leave their node or material are omitted, the root translation is always written. The reduction happens once, when the document is made; FBX, GLB and the viewer write and evaluate exactly the document's keys, so all formats carry the same keys.

Streaming (`🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧊️volume/🟦️.ts`, `🎞️clips/🟦️.ts`): `fragmentOf` became `fragmentPlan` (prepare, `consume` per frame, `finish`), `skeletonModel` became `skeletonPlan`, and `playClips` evaluates every frame once, hands it to the skeleton and to every fragment and drops it. Glyph tracks are created when their slot first appears and back-filled with the base value. Frames are kept only for requests with at most 600 frames (cache replay). Cancellation is checked at every frame; progress and the event loop every 20 ms (was: one `setTimeout(0)` per frame).

Consumers adapted (framework): validation (codes `bad-track`, `bad-times`; en/de texts), mechanism (`evaluateTrack`, exact slerp), scenes, FBX (curves at exactly the track keys; notice `track-duplicate`), GLB (`animationJson`), viewer controller; README of the kernel. Staffage: README, React playground (`retime`, `compose` via `timedOf` and `tabulate`), tests and 10 framework fixtures (converted once with a throwaway script outside the repo).

## 3. Before and after (scale 100, views light-solid, thermal, forces; one clip; gate grant 2000 MB)

| Asset and clip | Frames | Peak footprint before | Peak footprint after | Time after (export / re-check) | model JSON after | FBX after (light-solid / thermal / forces) | Track keys after (time table) |
|---|---|---|---|---|---|---|---|
| patio-heater ignite-and-warm-up | 13501 | killed at 2871 MB after 66 s (grant 2000, never finished) | 248 MB (export), 38 MB (check) | 28 s / 15 s | 0.86 MB | 0.22 / 0.31 / 0.46 MB | 6338 keys on 28 tracks (432) |
| patio-heater turn-down-and-shut-off | 27001 | not measured before | 290 MB | 52 s / 7 s | 1.01 MB | 0.23 / 0.33 / 0.46 MB | 8318 keys on 28 tracks (630) |
| mvhr-unit day-cycle | 54001 | not measured (the first attempt exited 1 within 74 s, cause not diagnosed; extrapolated 0.3 to 0.7 GB of JSON) | 439 MB | 64 s / 2 s | 20.7 MB | 0.81 / 0.87 / 1.92 MB | 311970 keys on 32 tracks (36211) |
| used-tumble-dryer drying-cycle | 144001 | killed at 3237 MB after 212 s (grant 2000) | 379 MB | 293 s / 3 s | 10.2 MB | 4.8 / 4.9 / 4.9 MB | 153663 keys on 39 tracks (144001) |

Before, every channel held every frame (patio ignite: 28 tracks x 13501 = 378028 keys); the FBX files were 0.2 to 0.3 MB for the 3001-frame kettle. All four after-runs are far below the 1350 MB target. mvhr and the dryer keep most keys because their drum and fan rotate continuously at a tolerance of 1e-9; their files are small because the time vector is stored once and every track holds only indices.

Re-check (second streaming pass, `🧰️sonnet-long-clips/verify.ts`): every original frame of every bone is evaluated again with `evaluateDrawing` and compared with the written JSON: worst translation error 0 m, worst rotation error at most 5.6e-16 rad, tolerance 1e-9, for all four clips (13501, 27001, 54001 and 144001 frames).

## 4. Proof (test-driven, language-agnostic)

New case `🧪️tests/🎞️clip-keys` (feature, vectors in `🧫️fixtures/🎞️clip-keys/🔣️.json`, TypeScript subject, python oracle): 11 synthetic signals (step with held levels, step read as linear, slow ramp whose per-frame drift is below the tolerance but adds up above it, kink, noisy sine, constant rotation with sign flips, slow rotation with sign flips, spin past half a revolution, wobble, colour ramp, colour step) with exact key counts where they are analytic, and the walk, idle-breathing and bag-swing clips of the sample figure with every original frame. Evaluators: numpy (`np.interp`, numpy slerp, python-jsonschema on the animation), three (`VectorKeyframeTrack` and `QuaternionKeyframeTrack` interpolants in double precision, `FBXLoader`), assimp (`assimpjs` channels interpolated by three's `Quaternion.slerp`). Rotations are compared as angles.

## 5. Tests that ran and results

- tsc library, react, site (`🧰️sonnet-tone-fill/tsc.sh`, 2000 MB): before the change 0 errors each; after the change 0 errors each.
- `🌐️site/🧪️tests/🧊️model-split` release build before the change: 7 of 7 markers, peak 2272 MB (run through `split.ts`, because `repo test-file` itself holds about 2 GB and was killed twice by the gate). The re-run after the change is recorded in section 7.
- Framework 3D model, all 46 test files under `🗿️model` with vitest 4 (config outside the repo, jsdom where the file asks): 904 passed, 1 skipped, 0 failed.
- React: playground-timeline, model-view, model-viewer-page and the other playground files, jsdom: 74 passed, 0 failed.
- clip-keys, subject against oracle with numbers compared to 1e-6: signals-numpy PASS, clip-json-numpy PASS (against python/numpy), signals-three PASS, clip-fbx-three PASS, clip-fbx-assimp PASS. key-bounds has no oracle (subject assertions only).
- model-skeleton: clip-sampling, world-travel PASS (tolerant comparison), between-keys, root-motion, fbx-replay PASS; model-looks animated-colours PASS.

## 6. Not done or not covered

- Nothing of the task is open. All four cases are green under the real runner (`repo test-file --level=quick`, real `semio_repo_test`, no watcher), 0 lagging files:
  - `🎞️clip-keys` (numpy oracle, raw subject input): 8 executed, 8 passed, parity 4/4 (signals-numpy, clip-json-numpy, raw-samples, key-bounds).
  - `🎞️clip-key-readers` (three oracle with assimp as second reader): 6 executed, 6 passed, parity 3/3 (signals-three, clip-fbx-three, clip-fbx-assimp).
  - `🌊️flow-model`: 18 passed, parity 9/9. `🧊️model-skeleton`: 52 passed, parity 26/26. `🧊️model-looks`: 18 passed, parity 9/9.
- The case is split in two because the runner picks one oracle implementation per feature (python for numpy, typescript for three): the three scenarios whose oracle is three or assimp cannot share a feature with the python oracle (the first run showed parity 2/7 with 3 errored). No scenario was dropped or moved to another mode; the seven scenarios are 4 + 3.
- `raw-samples` has a python oracle: numpy evaluates the exported tracks of the document at every raw sample (bones, glyphs, colours of cantilever-balcony moving-point-load forces and courier push-walk thermal, handed over as raw bytes) and states the same facts as the subject. `key-bounds` has one: numpy measures the largest turn between distant keys, the largest error of a spinning signal, the strict order of the time table and of the key indices of the rebuilt sample-figure clips, and compares the tolerances with the vectors, from the keys themselves.
- Register: `🔮️oracles/🔣️.json` has `numpy-staffage-clip-keys` (numpy 2.5.4 and jsonschema 4.26.0 from `uv.lock`, capability `staffage-clip-keys`) and `three-staffage-clip-keys` (three 0.182.0, assimpjs 0.0.10 as package, capability `staffage-clip-key-readers`), profile `ordered-json-v1`.
- mvhr-unit before-numbers were not measured (the old code is gone; the earlier exit 1 no longer occurs).
- Earlier `repo test-file` attempts of mine were ended by my own memory watcher (1000 MB grant, peak 1339 MB; 2000 MB grant, peak 2566 MB); without the watcher the runner admits the case at 512 MB and passes.
- Library, react and site typecheck: 0 errors each (library re-run after the split).
- FBX interpolates rotations as Euler angles between keys at most 15 degrees apart; the sample-figure clips are within the FBX tolerance (2e-5 m, 2e-4 per quaternion component) in three and assimp.

## 7. Per-frame check of bone, glyph and colour tracks of real clips

Every raw sample is compared with the document's tracks at its frame time (tolerances: 1e-9 vector and scale, 1e-9 rad rotation, 1e-6 colour). All within tolerance, peak memory 38 to 347 MB.

| Clip | Views | Frames | Worst translation | Worst rotation (rad) | Worst colour |
|---|---|---|---|---|---|
| patio-heater ignite-and-warm-up | thermal, forces, moments | 13501 | 0 | 3.0e-16 | 4.9e-17 |
| patio-heater turn-down-and-shut-off | thermal, forces | 27001 | 0 | 2.7e-16 | 0 |
| mvhr-unit day-cycle | thermal, forces | 54001 | 0 | 5.6e-16 | 1.7e-16 |
| used-tumble-dryer drying-cycle (33 glyph tracks in forces) | thermal, forces | 144001 | 0 | 5.6e-16 | 5.6e-17 |
| electric-kettle boil (temperature colours) | thermal, forces, moments, light-solid | 3001 | 5.0e-10 | 6.6e-16 | 5.6e-17 |
| courier-with-hand-truck push-walk (moving arrows, 91 glyph and 54 colour tracks) | forces, moments, thermal | 37 | 5.0e-10 | 9.0e-16 | 2.2e-16 |
| cantilever-balcony moving-point-load (14 glyph tracks, stepwise visibility) | forces, moments | 181 | 0 | 0 | 0 |

Kettle boil after the change: export 18 s, peak 224 MB (3001 frames, 44 tracks, 7572 keys, bone re-check rotation 6.6e-16 rad, translation 0).

## 8. model-split after the change

7 of 7 markers PASS, exit 0, 932 s, peak 2331 MB under a 2000 MB grant (before: 7 of 7, 974 s, 2272 MB; the peak is the CLI front, unchanged by this work).

## 9. Hook

`checkTracks` and its taps are gone from the volume module. One hook remains: `SharedModelOptions.onSample`, an optional per-sample callback (clip id, time, target, value), documented in the type. It stays because the glyph and colour samples exist only inside the frame plans and no exported function reaches them. Unused it costs one undefined check per sample. The check itself lives in `🧪️tests/🧰️support/🎞️track-samples/🟦️.ts` (`checkSamples`, optionally keeping the raw samples for the python oracle), used by the clip-keys scenario `raw-samples` (cantilever-balcony moving-point-load forces, courier push-walk thermal). After the refactor: `raw-samples` and `key-bounds` PASS (subject), shortest real check re-run (cantilever forces and thermal, worst 0), tsc library 2 errors in the sweep agent's file only, react 0, site 0.
