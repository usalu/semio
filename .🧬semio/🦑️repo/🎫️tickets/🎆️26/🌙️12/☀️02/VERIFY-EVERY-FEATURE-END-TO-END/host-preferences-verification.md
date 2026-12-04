# Browser host preferences verification

The existing React FEM preview on port 6086 served its HTML shell and the React renderer entry itself over HTTP. Chromium rejected the renderer's dynamic import and never mounted an interactive shell. This occurred before opening preferences. The [browser probe](verify-host-preferences.mjs) now records each HTTP failure and failed module request so a renderer entry failure can be traced through its dependency graph.

A fresh React preview initially refused a Vite compiler-cache override under ticket scratch. The production resolver requires the cache to be in the repository's products partition. The preview on port 6142 started with its own canonical products cache in 7,043 ms. Chromium mounted the real FEM 2D editor with 25 visible controls, zero page errors, and zero failed modules.

The browser opened the framework Settings, selected Dark and German through the visible comboboxes, and observed the `dark` class and `lang="de"` together with the visible localized Settings control. After a reload in the same context, the state remained German and dark. The context started with English locale and a light system color scheme. This verifies browser-local persistence through the real React viewer shell. Cross-device and native WGPU preferences are still open.
