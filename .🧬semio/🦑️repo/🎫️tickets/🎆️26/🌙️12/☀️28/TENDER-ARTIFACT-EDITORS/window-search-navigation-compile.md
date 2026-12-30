# WGPU window search navigation

The missing WGPU shell module now tracks keyboard choices by stable row ID and exact draft, uses the shared engagement ranker for tools, and prioritizes commands whose displayed names match the typed words. It preserves command label spacing and ellipses and lets Space continue typing a command name while the suggestion list is closed. Native matching uses the fields supplied by `WindowEngagementPossible`, including the displayed label, detail and shortcut.

The pinned toolchain compiled the module against the existing native declaration and normalization libraries. All five focused tests passed, including idle peer-window tool discovery, every shared tool-ranking fixture case, command confirmation, stable selection across reordering and German keyboard folding. The existing React and WGPU confirmation test files refer to a missing `confirmation.json`. The focused harness used the available ranking fixture and exercised confirmation directly.
