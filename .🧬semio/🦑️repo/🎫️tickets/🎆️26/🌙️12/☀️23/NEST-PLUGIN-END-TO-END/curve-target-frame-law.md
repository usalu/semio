# Curve target frame render law

The neutral scene fixture exercises pinned and unpinned placements on horizontal and vertical runs after a whole-target displacement. The source-native scene unit renders both the original and a reissued frame on the same held projection and checks canvas endpoints against the fixture, including no double translation. This unit is added but was not run through the native workspace while the compiler lane is occupied.

The light `curve-target-frame-check.py` extracted the production paint pose-selection and point-transform block and compiled it with the real linear engine through a small typed adapter. All four old/reissued frame and pin cases passed, as did an independent SQLite transform calculation. This focused extraction does not execute the full renderer, ownership path, or mounted UI. No production behavior was changed.
