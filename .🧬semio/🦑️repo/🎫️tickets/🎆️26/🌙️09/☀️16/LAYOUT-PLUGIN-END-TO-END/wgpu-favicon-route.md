# WGPU Favicon Route

The WGPU server uses its checked-in `🎯️targets/🧊️wgpu/🌐️server/🌐️.html` through `semioEmojiIndexHtmlVitePlugin`, and its browser config is constructed in adjacent `🌐️server/🟦️.ts`. The template lacks icon links and the config does not install favicon middleware. Chromium therefore requests `/favicon.ico`, which has no WGPU route. The React dev template already declares `/🛡️favicon.svg` and `/🔖️favicon.ico`.

Use the existing `semioFaviconVitePlugin` exported by `@semio-tech/ui-styling/builder/vite` in the WGPU browser config, passing `options.workspace`; its real framework logo sources provide the dark-round SVG and ICO, and its middleware serves both canonical emoji names and conventional `/favicon.ico` and `/favicon.svg` aliases. Add the same icon links as the React template to the WGPU HTML head. Links alone do not install the routes. The WGPU config refuses non-serve builds; do not infer a separate WGPU static build from the shared plugin's build hook.

Existing shared favicon contract fixture `🧰️framework/🔨️modules/🖱️ui/🎨️styling/🧪️tests/🧫️fixtures/🌐️favicon-delivery.json` and styling Vite tests cover the middleware. Add a WGPU configuration integration assertion for installed middleware and served exact emblem bytes, then verify the actual restarted browser has no favicon 404. This note is source inspection only; no edit or test was run.
