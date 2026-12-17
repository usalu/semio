# Viewer Copy Routing

The focused Viewer journey showed no Copy in the Actions pane, but this is not by itself a missing capability. The app builder injects framework clipboard verbs as app commands and binds their shortcuts; Viewer admits Copy and excludes Cut and Paste. The separate Actions roster does not automatically include the Copy command. The source command route maps app Copy to the reserved clipboard dispatch, and `ViewerApp` builds `ViewerClipboardWork`; Sourcing provides its selected-row clipboard fragment. A direct native unit test covers that fragment and rejects an empty selection, but it does not establish browser keyboard or clipboard behavior.

The focused journey is being updated to select a Viewer row, invoke Copy using the actual command shortcut, and verify clipboard and Editor paste. Its result is pending. No source was changed or component build started during this trace.
