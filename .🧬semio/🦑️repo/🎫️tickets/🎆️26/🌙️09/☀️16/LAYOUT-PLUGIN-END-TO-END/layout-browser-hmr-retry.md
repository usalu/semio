# Layout browser startup recovery

The HMR-enabled listener caused repeated main document reloads while the shared replica updated sources. The first Editor run failed with `Execution context was destroyed, most likely because of a navigation`. Editor Windows failed in its 15-second initial navigation. Both reports contain zero UI assertions. The original managed server was cancelled and its leases were released. Its wrapper receipt ended with exit 143.

The successor sets `SEMIO_VITE_HMR=0` and checks the served root for the Vite `hmr off` marker. It verifies the hashes of all three WASM cores, the manifest, bridge and worker before launching Chromium. The browser drivers now allow 90 seconds for initial navigation under cold load. The interaction and runtime readiness limits are separate.

Run `20261206T101918985Z-67403-lssny7` admitted Chromium on the revised listener using the same sealed Layout build `56be01b39975`. At 12:23 CET, the Editor recorded a painted 1045×1142 canvas and accepted the demo projection with two pages, three frames, and Blueprint and Preview windows. The selection, linked-asset and placement checks continue on this listener. Inspect each journey report before counting it as passed. The clipboard and incomplete Editor/Viewer plans are queued behind this run.

The local TypeScript lane reported OK after correcting the optional ShellHost action origin. The native painted archive test captured its input separately and remains subject to native compiler admission.

## Preview paint check

The first selection journey switched Blueprint's page and observed Preview's original published page option. Its next Preview screenshot differed by 24 pixels and failed the existing 20-pixel tolerance, before selection assertions. The driver now waits up to five seconds for Preview to settle and checks its page option again. It saves the before and after canvas images if the original tolerance still fails. Isolated retry `20261206T112542183Z-63265-81rr0h` is queued behind the current core plan.
