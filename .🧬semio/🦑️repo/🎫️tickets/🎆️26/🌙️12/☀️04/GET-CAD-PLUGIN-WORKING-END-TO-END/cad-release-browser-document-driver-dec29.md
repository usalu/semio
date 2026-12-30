# CAD release browser document driver

The shared acceptance helper waited for main-frame navigation after New. The current CAD shell creates and activates New in place. The helper now reads the active document identity from the public Documents list, starts New, and waits for a distinct identity and a ready Shape surface. The production flag also requires an empty scene. The helper closes the Documents dialog after checking it, including when a wait fails.

The neutral JSDOM fixture accepted an in-shell New with a distinct ID and empty scene. It rejected a distinct ID still displaying old objects and an empty surface with the unchanged ID. The fake browser refuses frame-navigation waits. [Mounted driver tests](/Users/ueli/Documents/semio/.cache/f/runs/20261229T134457694Z-80244-pptqjs/output.log)

The construction-plane workflow now starts Plane from Three Points from its exact Actions row and continues to check origin, axis and side picks, export, rename, reopen, activation, deletion and undo. Trusted Chrome previously located and started that exact row on the retained diagnostic build. The current full plane sequence remains part of the production qualifier. [Action witness](cad-workflow-qualification-dec28.md) · [Driver syntax](/Users/ueli/Documents/semio/.cache/f/runs/20261229T134240377Z-49108-d7sxqo/output.log)
