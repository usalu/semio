# Terrain orbit keyboard ownership

The viewport previously forwarded bubbled arrow keys from range, number, and button controls to Three OrbitControls, cancelling native control behavior. Orbit keyboard forwarding and the custom zoom handler now accept only unhandled keys originating at the focusable viewport itself. Existing viewport focus and keyboard navigation remain intact; cleanup removes the registered listener.

The language-neutral cases are exercised using jsdom and actual Three OrbitControls. Before the fix, the range, number, and button cases failed; after the fix, all six tests and 21 assertions passed (repo run `20261231T201042687Z-22653-lvrcuz`). This includes viewport panning, descendant controls, unrelated keys, cleanup, and custom zoom ownership. No browser or guest build was launched.

World3dHost also owns camera and object arrow shortcuts, so it now explicitly opts into routing arrow keys around Three OrbitControls. Standalone callers retain Three keyboard panning; the separate zoom guard remains unchanged. Four routed shortcut regressions failed before the change. The final suite passes 11 tests and 31 assertions (run `20261231T202053287Z-61159-lg1ki5`), covering routed modified and plain arrows, captured object nudge, native input keys, standalone panning, and zoom ownership. Browser verification remains with the release host run.
