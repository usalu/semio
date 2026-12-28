# World picture bridge

The world host imports a missing React bridge while the adjacent picture module already implements request parsing, PNG capture, scene restoration and downloads. The bridge observes the canvas state through the existing scene-host port, serves each new request once, and exposes cancellation and errors to the host. An initial request is treated as already served, matching the existing picture hook.

The focused React test checks initial suppression, cancellation before download, a successful byte download, and duplicate request suppression; both cases pass in Vitest and Testing Library using the real request parser. The existing picture test independently exercises sizing, filename normalization, frame restoration and compositing with Three.js; all five cases pass in Bun.

The first React run exposed duplicate declarations in chrome-safe-area. Both leading-navbar implementations held per-root values and notified listeners; one accepted negative widths and required a root, while the other accepted an optional root and rejected negative widths. The stricter implementation was retained. The duplicated leading-panel style functions were identical; one was removed. The same React test then loaded the real picture module successfully. Full project integration and type checks remain unverified.
