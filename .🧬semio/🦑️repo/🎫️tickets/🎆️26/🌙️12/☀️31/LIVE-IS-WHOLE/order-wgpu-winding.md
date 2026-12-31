# 📮️ Landing order: `wgpu-winding-merged-stage`

Sum `5df74ea199817ec46c0b233efce2083731d4a3b042ccdcef871713a73da7f324`, 4 files. Mirrored winding of the wgpu pipelines is whole: g1-m10's four refused files, with g1-m07's own label for each mirrored pipeline

## Command, from the root of the checkout

```bash
python3 -I ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️17/SATURATE-WORK-FLEET-WITH-REMOTE-EXECUTION-AND-REMOTE-CACHE/apply-stage.py" wgpu-winding-merged-stage --write
```

Dry run at 05:25:01: rust names, exit 0 [rust] wgpu-winding-merged-stage: 4 Rust files, 0 mounted nowhere (not judged), 3 crate targets, 0 new breaks, 0 there before; 82 s; RECEIVERS: nothing new is asked for by a changed file; dry run, nothing written.

## Receiving machines, g1-m03 among them

- RECEIVERS: nothing new is asked for by a changed file
- Read at 05:25:01, records first, then the machine itself.

## Files in their order

1. changed `🧰️framework/🔨️modules/🖱️ui/🖌️render/🔌️device/🦀️.rs`
2. changed `🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/🖍️draw/🎮️execution/🔌️device/🦀️.rs`
3. changed `🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/🖍️draw/🔧️pipeline/🏭️factory/🏗️pipeline-resources-construction/🦀️.rs`
4. changed `🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/🖍️draw/🔧️pipeline/🏭️factory/🏗️pipeline-resources-construction/🌍️world-geometry-pipelines/🦀️.rs`

## Way back

```bash
python3 -I ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️17/SATURATE-WORK-FLEET-WITH-REMOTE-EXECUTION-AND-REMOTE-CACHE/apply-stage.py" wgpu-winding-merged-back-stage --write --receivers-read="roll-back of wgpu-winding-merged-stage"
```

It puts the 4 changed files back to live's text of 05:25:01; new files stay and nobody loads them then. It fits only once the stage is live.

## Papers

- **What breaks without it:** since 31 December, 04:36, live's wgpu draw crates ask for `FrontFace::Clockwise` and `CounterClockwise`, which `🖌️render/🔌️device` does not define (it has `Ccw`, `Cw`). By reading, no crate above `semio-ui-wgpu-draw-execution` can compile; live alone was not compiled to show it.
- **Where the texts come from:** g1-m10's four files, refused between 04:35 and 04:39 because g1-m07 had changed them on 30 December; about ten companion files went through. g1-m07 had built the same feature with 3 mirrored pipelines, g1-m10 has 12. From g1-m07 the separate label of each mirrored pipeline is kept (`build_winding_pipeline_pair`).
- **Compiled (g1-m17, 05:10 to 05:19, prototype, library only):** exactly these four texts. `semio-ui-wgpu-device`, `-draw-execution`, `-pipelines`, `-render`, `-engine` finished with warnings, no error. **The run as a whole ended with exit 1:** two other crates (`semio-plugin-host-wit`, `semio-os-config`) failed because my source folder lacked `.wit` files and a schema index shard. Log: `🗑️generated/carried-whole-6-renderer-lib.log`.
- **Not run:** any test (the winding tests of both crates among them); the shell crates above; a real picture on screen; the Metal target, which by reading does not use `front_face` at all.

## Tests to run on live afterwards

None named.
