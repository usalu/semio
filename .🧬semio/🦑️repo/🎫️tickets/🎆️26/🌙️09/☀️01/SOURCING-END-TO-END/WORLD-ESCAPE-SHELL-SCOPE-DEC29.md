# Viewport Escape ownership

The World3d selection handler now uses the same shell-scoped popup arbitration as the document-level key handler. A menu in its own shell receives priority. A menu in a neighboring shell leaves the selected viewport free to handle Escape.

The neutral fixture now mounts real menu elements in the addressed and neighboring shells. The neighboring-shell case reproduced the global-selector failure before the change. All 10 mounted selection Escape cases passed after the change. These are jsdom key events. A freshly built Pages browser run remains pending.
