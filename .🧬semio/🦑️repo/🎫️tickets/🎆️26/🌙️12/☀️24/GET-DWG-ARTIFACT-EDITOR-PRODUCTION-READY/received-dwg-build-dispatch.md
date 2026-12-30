# Received finite DWG build dispatch

The shared root command had lost the branch for a received React build. Both build and serve requests entered `ServeScript`, so even a successfully staged fresh DWG cut could start a server instead of returning a finite artifact.

The command again verifies the received execution root and workspace, then dispatches `purpose === "build"` to the distribution BuildScript under the cut execution root. It passes the exact requested variant, renderer and profile and the received cut and control. WGPU and React serving continue through their existing entries. The finite distribution method owns the output receipt.

The new source-wiring regression failed before the repair in `20261227T031008753Z-86468-rr1miw`. The repaired request, restart and dispatch suite passed four cases with 51 assertions in `20261227T031037983Z-90872-gqlq4s`. Full Vite execution and Pages staging remain pending.

At 04:52 CET the same dispatch branch and the paired distribution build method were absent again in the live tree. I reapplied the dispatch while preserving its surroundings. The same four tests and 51 assertions passed in `20261227T035247160Z-43989-l1qjrn`. The dispatch advisory claim was granted. The conflict listing contained no entry matching either exact path. Blocker `g1-m17-442` records the recurring loss. The active build remained before source capture.
