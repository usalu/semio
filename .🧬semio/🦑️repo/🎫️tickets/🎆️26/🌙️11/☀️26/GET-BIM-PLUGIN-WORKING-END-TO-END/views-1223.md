# Findings 53 to 57: `views-1223.patch`

Against live, 35 files, applies with `patch -p1`. Shares no lines with `gestures-typed-line-1223.patch`. Nothing compiled or run: the patched TypeScript only transpiles, the JSON files parse.

## 53 Scale and place on view change
Plan and section window configs gain `cameras` (camera per view left), with schemas. A view left before gets its camera back. A plan view without one keeps the current scale and place (plans share one plane); a section without one is framed anew; a window never framed is still framed. Used by `setView`, storey up/down and `createEntity` of a storey. A framing tick counts as touched: the guest cannot tell it from the author's own zoom.

## 55 Sheet camera
`setCamera` had no arm for the sheet window; added. The sheet sends its own paper pose, not the plan's. Host: a refusal of an operation a tick started is logged and not announced (`quietOperationFaultsV1`). Which path showed the notice was not reproduced.

## 56 Properties of one section
Rows that read nothing for every selected entity are left out. Opening width and height now read empty when not overridden (so they stay), and an empty value clears the override. `number()` rounds to a millionth for every field; `measured()` is gone.

## 57 View placed on a sheet
Default is the floor plan of the working storey (the addressed plan window's view in `createEntity` from a plan window) while it is not on that sheet, else the next drawable view. A plan `setCamera` now sets the working storey. Limit: presence holds the storey, so a ceiling plan resolves to that storey's floor plan.

## 54 Opened IFC file
Import created no plan views (only authored semio views came back). The natural-file route now adds one per storey without one, named after the storey. Framing was not changed: plan and 3D windows frame themselves while never framed. Why the 3D camera stood beside the model is not explained; repeat with a complete import. One untested suspicion: a fit that happens before any solid exists marks the window framed.

Use `views-1223-1223e.patch` for the frozen tree `~/.frz/bim-1223e` (applies there alone and after `gestures-typed-line-1223.patch` and `edit-hash-1223.patch`); `views-1223.patch` is against live.
