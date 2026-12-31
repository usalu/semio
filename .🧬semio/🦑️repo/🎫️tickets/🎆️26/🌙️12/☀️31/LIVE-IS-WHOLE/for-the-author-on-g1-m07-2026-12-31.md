# 🪞️ For the author of the mirrored winding on g1-m07

Your three mirrored wgpu pipelines of 30 December and the twelve of g1-m10 were the same feature, built twice. Since 31 December, 05:28:25, live holds g1-m10's texts in four files, because about ten of its companion files already used those names:

- `🖌️render/🔌️device/🦀️.rs`: the enum is `FrontFace::{CounterClockwise, Clockwise}`, no longer `{Ccw, Cw}`.
- `🎮️execution/🔌️device/🦀️.rs`, `🏗️pipeline-resources-construction/🦀️.rs` and its `🌍️world-geometry-pipelines/🦀️.rs`: your `winding_pipelines(device, descriptor, label)` is now `build_winding_pipeline_pair(device, descriptor)`.

Kept from your work: every mirrored pipeline has a label of its own; it is now made from the normal one with `_mirrored` behind it. If your checkout still holds the old texts, take live's before you edit these files again.
