# React Window Selection Progress

The React shell host checks a requested panel path against the live dock and its requested side before admission, and rejects focus for window IDs absent from the shell's mounted-layout index. Mobile panel path dispatch is supported when the same path exists in the mobile model. Focus dispatch also requests keyboard focus using the existing focus-window routine.

The corner-to-side mapping is inferred: corner anchors belong to both adjacent sides.

Eight neutral panel path cases pass in both repo test-file and isolated Vitest, with a fast-deep-equal oracle. An isolated React hook test also passes, covering valid reveal and focus dispatch and rejection of missing windows, empty paths, wrong prefixes and wrong anchors. The first repository MCP typecheck timed out at 300 seconds; a retry is running. The hook test was registered in the renderer Vitest config and its repo test-file run is pending.
