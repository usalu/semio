# WebGL availability and context recovery in Chromium

The repository-selected Chromium successfully ran the live graphics helper from a browser-targeted bundle. A real WebGL2 canvas emitted a preventable loss event and then emitted a restoration event on the same canvas. The detached watcher ignored the event dispatched after unsubscribe. Chromium launched with `--disable-webgl` correctly reported the live helper as unavailable. Both checks passed in `20261228T081955594Z-42801-f7mrm7` using [the browser check](world-webgl-chromium.ts).

The harness schedules restoration after Chrome finishes dispatching the loss event. The first attempt requested restoration in the same event dispatch and timed out. The final run uses the repository browser launch defaults plus the explicit unavailable test flag.

[The availability regression](world-webgl-availability-0817.md) covers browser documents without a global WebGL2 interface. The mounted canvas-device tests cover scene retention, retry replacement, stale events, and unmount. The Chromium check exercises the actual graphics context and listener. The complete packed BIM application still needs its separate browser acceptance run.
