# React Window Selection Progress

The React shell host checks a requested panel path against the live dock and its requested side before admission, and rejects focus for window IDs absent from the shell's mounted-layout index. Mobile reveal projects the addressed tab into the mobile tree, allowing its path to differ from the current dock. Focus dispatch requests keyboard focus using the existing focus-window routine and updates the owning auxiliary workspace's active window.

The corner-to-side mapping is inferred: corner anchors belong to both adjacent sides.

Eight neutral panel path cases pass in both repo test-file and isolated Vitest, with a fast-deep-equal oracle. Two React hook tests pass in repo test-file and isolated Vitest, covering valid reveal and focus dispatch, mobile projection, auxiliary workspace focus, and rejection of missing windows, empty paths, wrong prefixes and wrong anchors. Repository MCP typecheck timed out at 300 seconds; a later retry remained pending and was stopped.
