# Print image profile container admission

The shared ICC reader now rejects duplicate JPEG APP2 profile segments and stops when the total profile reaches the existing 4 MiB limit, before concatenating segments. Valid out-of-order segments retain their exact profile bytes. Missing and zero-numbered segments fail admission.

The five neutral cases in [the profile assembly fixture](./layout-print-jpeg-profile.json) passed against the actual Rust container reader in `20261228T014742239Z-10300-4sia6v`. The independent Sharp path created a Display P3 profile, assembled the valid out-of-order profile and returned the same bytes. This check covers the shared reader used for conversion. Layout's paid row-stream export still needs that profile transform before compositing and an independently verified PDF output color space.

## Exact profile identity check

The shared profile transform no longer treats a few sampled colors as proof that an RGB profile is effectively sRGB. For each output channel and its 256 input codes, the check evaluates the independent extrema of the other two channel terms. This covers every RGB combination while preserving alpha and avoiding a three-dimensional scan. Two mixed-color witnesses produced a two-code error under the old identity shortcut in `20261228T020421326Z-57305-n0i6lo`. Both now retain the required transform. Three neutral cases matched the independent CSS Color implementation, and eight existing container cases matched Sharp and the neutral reference in `20261228T020528965Z-60072-my3p0m`. The current release guest predates this live framework change.
