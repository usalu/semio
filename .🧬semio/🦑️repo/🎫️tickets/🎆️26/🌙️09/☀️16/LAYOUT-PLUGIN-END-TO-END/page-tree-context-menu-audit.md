# Page Tree Context Menu Audit

The editor-selection Chromium receipt shows both page rows published after demand settled and Preview focused. Right-clicking Page 2 times out waiting for Active page; the screenshot shows the selected row and no menu.

Layout artifact page rows carry an activate binding for setActivePage. Layout context-menu generation separately expects a first hit with ID layout-document.page.page-2 and chooses its target window from view state; it suppresses Preview canvas, not a non-canvas tree target.

React Interpreter node-tree treeItemToTreeData builds the tree row ID, activation, hover, and declared row actions, but supplies neither a dynamic context menu nor a handler that calls context.requestContextMenu with that row hit. Shared TreeItem merges only row actions and static contextMenu; TreeItemRowContextMenu renders bare children when those are empty. In contrast scene hosts explicitly call requestContextMenu, and the shell forwards such requests to the plugin with a panel view context if no window instance is supplied. Therefore the page-row right click has no identified route to the Layout menu producer. The receipt does not by itself prove what request would contain if another listener were installed.

A complete shared fix should construct a tree/panel surface request with the semantic record key as its hit (not the prefixed DOM ID), pass it to the existing host requestContextMenu, preserve the focused window in panel view context, map the returned specs and display at the pointer, and cover empty/refused/stale requests. Verify the resulting action addresses Preview while Blueprint stays on Page 1. No source was changed in this audit.
