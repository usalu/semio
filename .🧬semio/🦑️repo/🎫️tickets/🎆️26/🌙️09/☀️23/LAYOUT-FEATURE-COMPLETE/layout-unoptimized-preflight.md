# Layout guest Chromium preflight

Chrome 159.0.8154.113 compiled all three freshly transpiled Layout cores using WebAssembly JSPI on an isolated loopback origin. The authored component bridge, host shim, and Preview 2 vendor modules instantiated the guest and checked channel compatibility. A kernel-issued bounded admission reached the guest's `describe()` export, which returned exactly one turn receipt with no held refusal. The canonical descriptor bytes matched the immutable component model.

| Verified input or output | SHA-256 |
| --- | --- |
| Retained component | `0f810c89c2369cfd9ad5a5db780fc3344ec9748dd7c101cbf81e043305e7325d` |
| Main unoptimized core | `fb87d0916293e8175978312217091f8fd8ff542587f62acab1a31d107ebaeec4` |
| Second unoptimized core | `e5aa0528111d9d9c8497fa44adc2d9645cffec88af6c2cc336a583f8faa43a07` |
| Third unoptimized core | `25b4499f989c56334a06ba92f072c0aa3f8df00d61b94694a18721888a6dbed3` |
| Semantic descriptor | `9499f80beb4c6175f268d3b38df9a28d3b62d11205fde11e91c9b48df3d77419` |

The successful final run was `20261226T222700986Z-18747-gl2czx`. The app-local runner stages verified copies of the transpile entry's JavaScript and core files, serves them through raw Vite middleware on an ephemeral loopback port, and removes its staging directory on exit. The bridge and descriptor code come from the component's immutable source cut. The read-only vendor files come from the earlier local release output. The receipt served to the bridge is the genuine raw component receipt, which the bridge uses to set content-addressed core URLs.

The preflight establishes the unoptimized guest's Chromium instantiation and descriptor round trip. Binaryen optimization, browser publication, application startup and the Pages user journeys require their corresponding release checks.

## Reproduce

Run from the checkout root with the retained model, canonical transpile entry, published directory containing the Preview 2 vendor tree, and immutable source cut. The last argument can point to an installed Chromium executable when the Playwright-managed browser is unavailable.

```sh
repo tools exec --light bun -- <ticket>/layout-unoptimized-preflight.ts <retained-model> <transpile-stage> <plugin-modules> <source-cut> [chromium-executable]
```


## React host boundary

The Specific browser build only accepts the authored test module-root override in Vite serve mode. The override resolves one closed test artifact under its fixed paths. Its module set, activation and retained materialization are bound to prototype variant `s` and the exact plugin roster `["gis", "space"]`. The stage validates the selected GIS component, descriptor, bridge and generated cores. A Layout module from this preflight cannot satisfy that receipt.

The General React boot API accepts plugin URLs and a backbone worker factory from a composition caller. Exercising that API with the test Layout guest would require a separate source-level shell harness with the admitted Layout catalog and a real actor worker. The existing Rollup output publishes its own assembled inventory. Its previous Layout descriptor SHA-256 is `030a522bde5db824505f50e0a7b3aab06ea801b1c90c248354ee0b7de9d935d0`, which differs from this guest. The standard Layout shell edit journey remains pending the published browser generation.

Source entry points are `✏️s/🧑‍💻dev/🧩️catalog/🌐️browser-host/🟦️.ts` for the closed browser-host test roots, `✏️s/🧑‍💻dev/🧩️catalog/🏗️builder/🟦️.ts` for their Specific builder installation, and `✏️s/🧑‍💻dev/🚀️entry/⚛️react/🟦️.ts` for the composition caller.
