# Browser Acceptance Audit

The 2026-12-14 browser report records the Demo composite and navigator rendering and a brush stroke appearing in both, followed by undo, redo, still-PNG import, APNG refusal and locale switch. It does not record switching all six examples or inspecting editor command and import/export source transitions. The 2026-12-12 report records editor/viewer switching, PNG import/export, archive reopening and painting after reopening, but does not establish six-example coverage or current source behavior. These are historical observations, not current-run evidence.

The recorded launcher target is `@semio-tech/framework-os-dev:dev-raster-react-prototype`; the corresponding repository invocation is `repo run @semio-tech/framework-os-dev:dev-raster-react-prototype`. The raster entry requires `VITE_SEMIO_PLUGIN=raster`. The report does not specify additional launcher arguments. The December 14 two-client check was not available because the remote was detached. Its recorded German labels, imported layer localization and announcement gaps need current verification.

## Current registry

The production Raster Editor app registers two selectable document examples, Demo and Emblem Study. Its separate Demo Session is a command-tape fixture exercised by unit tests. The React workflow checks the full example menu, confirms each example’s layer points to a materialized asset, and independently checks visible source palette colors in both Editor windows and both Viewer windows.
