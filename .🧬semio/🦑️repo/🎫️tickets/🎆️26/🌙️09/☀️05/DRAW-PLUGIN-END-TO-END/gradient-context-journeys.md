# Gradient and context-menu journeys

On the p1 preview, the Chromium context-menu case passed: it selected two layers, opened the canvas context menu while retaining selection, and opened the layer context menu.

The gradient case originally used an unscoped positional option and the node-edit shortcut. The actual inspector uses a scoped Fill Type control and the linear gradient is selected by its localized name; the gradient handle is operated with the selection tool. The case now restores canvas focus and confirms deselection before the reversible operation. Chromium passed gradient handle drag, visual undo, and redo in English and German.

Focused reports are under generated/j-context, generated/j-gradient-3, and generated/j-gradient-de. No broader browser suite was run in this audit.
