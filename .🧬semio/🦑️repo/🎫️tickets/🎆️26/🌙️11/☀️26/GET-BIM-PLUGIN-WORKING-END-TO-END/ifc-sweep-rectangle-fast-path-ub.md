# Rectangle Sweep Extents Candidate

Narrow ordinary stage ub changes three files: authored/profile/🦀️.rs shares rectangle_outline with profile_polygon; element-solids/wall-sweeps/🦀️.rs computes finite rectangle extents from those stack-allocated points using the same normalized minima and maxima as section_of; and element-solids/wall-sweeps/🧪️tests/🔬️unit/🦀️.rs compares output bits to the existing normalized warm outline. Other profiles and non-finite rectangle dimensions retain the original section_of path. Finite zero, negative and large dimensions preserve that normalization, including the original polygon reversal having no effect on extrema.

Language-neutral rectangle vectors and the Python oracle passed five cases (20261212T041451784Z-60343-ljiakz). Rustfmt parsed the three staged Rust files (20261212T041451797Z-60342-dschzu). Live and stored base hashes still match the stage descriptor. The Rust parity test was authored but not compiled or run.

SHA-256 postimages: profile e8e481fc1e3866d3077eea99b56b96d212118bd7e3440fd7ce666c5f02218292; sweep f5e7b387594311037319a69b05a4f2167f9fcb8cc828e9c412a2ea74cd99058e; test 107771aab892de99c13da1a5e54f8da860906166792694b63f5472e4b1ce85f7.
