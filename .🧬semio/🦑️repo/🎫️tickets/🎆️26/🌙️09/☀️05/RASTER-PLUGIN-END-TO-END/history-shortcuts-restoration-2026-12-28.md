# History shortcut scope restoration

Live Interpreter, its tree-node and button views, ShellHost and tree-windows imported an absent tree-windows/history-shortcuts module. It was absent from live, the frozen bundle, check and native 59093 closure. The authored history-body fixture binds Undo/Redo through the active app controller.

The canonical module supplies HistoryBodyScopeContext, HistoryShortcutSettingsContext, historyActionVerbV1 and useHistoryShortcutV1. The classifier recognizes only an activation binding for undo/redo whose scope exactly matches the current controller. The hook publishes the shell's effective chord using the shared accessible formatter only in the matching History body; unrelated buttons retain their authored shortcut, while an empty override removes it.

A neutral binding matrix, Ajv fixture check and mounted context plus Undo/Redo default, override and empty-override tests pass 4/4 (20261228T201615080Z-8509-f367rx). Missing module and missing hook were demonstrated red first (20261228T201131025Z-70131-n8bdqc and 20261228T201525427Z-3629-kw158l). Root reports canonical live-raster-link-2016.log has no history-shortcut diagnostics. The real History body suite remains blocked by separately owned missing World3d shot-frame (20261228T201405891Z-94024-u0t53w); it is not claimed green.
