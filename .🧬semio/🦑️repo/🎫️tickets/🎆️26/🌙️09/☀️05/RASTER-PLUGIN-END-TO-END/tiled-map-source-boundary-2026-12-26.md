# Tiled-map source ownership

The Surface release source guard reported 4053 active lines against the 4000-line tiled-map host limit. The world-space overlay spatial index is a pure consumer of model-owned overlay tables, projection, and canvas points. Its existing source file is now declared by tiled-map-model, and the host imports the public index interface from that crate. Only declarations and cross-crate visibility changed; the grid, projection, and query algorithms were not rewritten.

The existing language-neutral overlay-picking fixture and Rust tests compare indexed picks, rectangle and lasso queries with independent brute-force paths, including seeded features. They were not run during this extraction. The targeted source-closure analyzer was cancelled while waiting for capacity to prioritize the canonical Surface producer; the canonical Surface release remains the compile and admission check.
