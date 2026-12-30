# Layout Preview trim acceptance

The blank authoring journey captures Preview before and after creating a rectangle that crosses the right page edge. The browser can reflow its canvas when Command closes, and the camera can recenter the page. The acceptance check locates the white paper and its pasteboard in each capture. It verifies the frame color at a projected document coordinate, verifies that the color reaches the right paper edge, and rejects frame-colored pixels anywhere on the pasteboard. Both captures are retained with the journey report for inspection.

The PNG regression uses Sharp to rasterize a blank page, a correctly clipped frame, a frame leaking onto the pasteboard, and a frame stopping short of the trim. It exercises different translations, viewport dimensions, and camera scales. The check reproduced the old screenshot-size failure on run `20261229T122919916Z-88062-wqlzrn` and passed on `20261229T123054039Z-92166-8yuaij`.

The actual composed Preview from the previous native run was replayed against a separately rasterized blank reference on `20261229T123117823Z-93614-ucasm9`. The real capture had 1,702 frame-colored pixels on the page and zero on the pasteboard. The frame reached the right trim and covered the projected document coordinate.

The Pages `--demo` option now includes Preview page navigation, keyboard commands and PDF export. The download fixture activates the requested dock window after closing Artifact and checks it at command dispatch and submission.
