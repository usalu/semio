# Mirrored world pipelines

World pipeline resources now include mirrored opaque, translucent and shadow variants. Each mirrors the existing descriptor with clockwise front face; original culling, blending and depth states remain unchanged. The render-device interface exposes front face with counterclockwise default, and the WGPU backend maps both choices.

A focused source comparison confirmed each pair differs only in front face and label (run 20261230T184647427Z-93359-masu54). UI source scan found no explicit primitive state literals lacking defaults. No Cargo build was started; the release owner coordinates compilation and runtime validation.

Each normal/mirrored pair now shares one descriptor passed directly into a helper, which changes only label and front face between pipeline creations. Descriptor parity therefore holds by construction; live graph compilation remains the integration check.
