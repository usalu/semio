# Native 2D direct-cold profiling mode

The existing capacity-owned runner accepts an opt-in `--direct-cold` after the native 2D directory:

```sh
repo '<ticket>/run-preview-browser.ts' --native-2d '<release>' --initial-example --drag --retention --direct-cold
```

Only this mode uses a new Playwright browser context configured with `serviceWorkers: "block"`. It requires an observable service-worker API and a null controller after initial navigation, editor chrome, baseline edge paint, edited edge paint and, when requested, reload navigation and repaint. The existing actual slider/edge-paint and retention witnesses still decide success. The direct-cold timing and failure evidence uses distinct filenames and includes monotonic controller observations and the build identifier; partial observations are saved on failure. Default context setup and default evidence names remain unchanged.

This is a fresh browser context on the owned loopback origin, with the browser's default HTTP cache policy. It is not a disabled HTTP cache, OS cache reset, production network sample, controlled-cache warm comparison or proof of offline readiness. The retention phase is a same-context warm reload. No cache or service-worker registrations are deleted. The browser test has not been run, so the context option and observed controller states have not yet been witnessed in Chromium.

The neutral option/controller fixture, independent Ajv schema and jsdom navigator test cover blocked-context construction, default compatibility, correct controller reading and refusal of a controller or absent API. Options, phase timing and retention diagnostics pass together: 9 tests, `20261228T201036348Z-2341-h4x9ii`. The updated smoke syntax check passed `20261228T201006702Z-1096-a0rzpl`. The test-first missing-helper run was red `20261228T200909115Z-98174-42i6yx`. No browser or heavy build was launched.
