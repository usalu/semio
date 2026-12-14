# Viewer Command Acceptance

The Map and Terrain Viewer manifests publish no app commands. Map retains its `setCamera` view action; Terrain declares no actions. The acceptance check first sees an Editor document command, switches to the same document's Viewer, requires the Viewer role chip, opens the Command dock, visits each rendered category, and requires visible category content before checking Editor command IDs and Viewer mutation IDs. It checks row and staged-form execute IDs against the renderer's command panel contract.

Five focused Node stub tests pass; the acceptance script and helper pass Node syntax checks. No live signed browser run was performed for this change.

## Empty command categories

The Viewer category regression failed before the change because the witness demanded a command row or form. A category may have empty sections. The witness now scopes queries to the supplied shell, accepts either active role switcher or role chip via their renderer-owned role and app attributes, and requires the visible bottom-middle panel to identify the selected category and render its body before examining IDs. The Editor command sentinel remains mandatory.

The focused Node suite covers an empty category, permitted Viewer command, leaked Editor rows and forms, Viewer mutations, missing panels or categories, unsettled body, wrong focus, and the Editor sentinel. Six tests pass. No browser run was performed.

A normal empty dock has no canonical DOM marker: Panel returns null when there are no tabs, and its empty marker appears only during a tab drag. The witness therefore fails closed when the Command root is absent. Supporting a canonical empty-dock result requires a renderer-owned settled marker or another authoritative witness.
