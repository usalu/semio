# Surface refusal live import

The prior Vite site run reported that the turn-settle module lacked `SurfaceRenderRefusedError`. The current shared tree already exports that class at `PluginRuntime/🔁️turn-settle/🟦️.ts:370`; it retains the reason and missing surfaces and extends `Error`. Module-loader imports the same class and handles it after intake explanation. No matching live claim appeared. No product edits were required.

A light Bun import of both actual modules and a check of the class fields passed: `20261228T193129610Z-4265-1bmp2m`. The existing turn-settle owner suite passed three tests including required-surface refusal: `20261228T193122076Z-3864-m45k9z`. These results do not prove a full Vite build or browser execution; neither was launched here.
