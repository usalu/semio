# glTF animation playback review

The current shared worktree already implements the requested playback path. `👁️viewer/🧩️surface/🪟️viewport/🦀️.rs` publishes `rig_json` assembled by `🚪️io/🎬️scene-assembly/🦴️rig/🦀️.rs`; that code decodes animation samplers and channels into clips. The renderer `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🟦️.tsx` mounts `🎞️rig/🟦️.tsx`, which attaches a display-rate stage and transport. `🎞️rig/🎛️transport-bar/🟦️.tsx` exposes clip selection, play/pause, and a labelled scrub slider. Playback is local to the renderer rather than a document mutation on every frame.

The language-neutral `🎞️rig/🧫️fixtures/🎞️rig.json` is exercised by `🎞️rig/🧪️tests/🧬️lane/🟦️.test.ts` and the stage and pose tests. `🎞️rig/🧪️tests/🎭️stage/🟦️.test.ts` and `🦴️pose/🟦️.test.ts` compare sampled geometry to three.js GLTFLoader and AnimationMixer; `⏯️transport/🟦️.test.ts` independently compares looping time with three.js and checks seeking and play/pause. Animation pointer channels are explicitly reported unsupported by scene assembly.

No duplicate implementation was added. This was source inspection; the existing tests and browser playback were not rerun in this review.
