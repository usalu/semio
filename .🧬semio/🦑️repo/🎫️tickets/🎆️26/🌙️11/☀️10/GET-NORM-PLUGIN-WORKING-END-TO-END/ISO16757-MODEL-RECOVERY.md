# ISO 16757 Model Recovery

The native checks compile reported a missing `count_shape_occurrences` and the old one-argument `static_symbolic_xy`. The occurrence count and its `Overflow` refusal were restored from `.cache/f/lost/1796989242024-000000-g1-server`; the reference-aware symbolic-plane traversal was restored from `.cache/f/lost/1796954987750-000010-g1-server`. Only those definitions changed in the model files.

A light source check matched both restored function bodies byte-for-byte to the preserved versions. The existing language-neutral symbolic-plane fixture has 21 cases, including planar, lifted, tilted, bound and cyclic references. This check did not run native behavior; the managed Rust compile and fixture test remain pending.
