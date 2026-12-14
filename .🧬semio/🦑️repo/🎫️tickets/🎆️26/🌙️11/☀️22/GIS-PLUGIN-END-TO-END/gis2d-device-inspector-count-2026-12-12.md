# GIS2D Device Inspector Count

The retained GIS2D browser reached a painted Map and failed the edit stage before its first mutation. The acceptance script located the Map positions row but read its tree label and expected a combined `Positions <count>` string. The Map inspector publishes the localized label and the numeric count separately as the tree description. This is acceptance selector drift; the run reported no page or console errors.

The device runner now waits for the owned positions row's visible numeric description before reading it, and continues to require the exact increment and undo count through the same description. A focused stub regression verifies the numeric description selector, exact matching and unsafe integer rejection; both tests pass, and the runner passes Node syntax checking. No browser was started by this correction. A physical rerun is still needed to verify the selectors and the remaining gesture stages on the retained server.

## Window identity preflight

The default Map window has actual kind and instance id `gis2d-main`: the edit layout passes that kind unchanged, and the renderer creates its base window with `id: kind.id`. The browser chrome identifiers are nevertheless `gis2dMain`, because the shared `childElementId` normalizes each segment to camelCase. The runner's `framework.window.gis2dMain` selectors therefore match the declared DOM ID construction. The action tree constructs `action.addFeature` and `action.addFeature.arg.label` rows, and its execute button uses the same normalized window ID. The render modes and initial colored style also match their current declarations. The earlier warning that the window selector might be wrong was incorrect. No harness change was made; live rendering and remaining stages still require the physical rerun.

## Command route correction

The physical rerun passed the numeric inspector read and failed waiting for `action.addFeature` in the window Actions pane. Current Map declares `addFeature` as an app command. The action pane resolves window and app actions; the document command category owns app commands. The device harness now opens Command → Document and stages and executes the fully qualified Map app command. The original exact count increment and undo checks remain. Two focused stub tests cover conditional tab navigation, command staging and execution; the runner also passes Node syntax. The command panel selectors are derived from current source and still require physical browser verification.

Physical verification passed in retained Desktop Chrome run `20261212T092041724Z-48722-3ur2mz`. The app-scoped command route added one position, Undo restored the exact prior count, and the three basemap modes passed. The run rendered the real WebGPU Map, delivered 49 tiles and reported no console errors.
