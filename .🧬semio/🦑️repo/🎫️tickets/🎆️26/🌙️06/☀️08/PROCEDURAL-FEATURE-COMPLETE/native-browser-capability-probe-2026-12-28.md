# Native browser capability probe

The ticket-local `run-native-capability-probe.ts` uses the existing rooted command and 1,024 MiB capacity admission pattern. It validates one engine before acquiring capacity and launches `native-capability-probe.mjs` as its owned child. Once execution is authorized, run one at a time from the repository root:

```sh
repo <ticket>/run-native-capability-probe.ts chromium
repo <ticket>/run-native-capability-probe.ts webkit
repo <ticket>/run-native-capability-probe.ts firefox
```

The child binds an ephemeral loopback server and disposable Playwright context, serves a real ES module worker and a gzip sample, then outputs one bounded JSON record with engine, version, the actual authored `browserSupportV1` result, and observed capability booleans. Observations include a module worker message, JSPI functions, a minimal real streaming Wasm compilation, gzip decompression, IndexedDB open, Web Locks acquisition, one-pixel WebGL2 readback and BroadcastChannel presence. Chromium uses the same software-allowing flags as the native smoke; Firefox reuses the existing isolated macOS app-data helper under unique ticket scratch, removed in finally. Unsupported capabilities are reported as data; launch failure is an error.

`authoredSupport` is the current source predicate, which checks worker-option access and storage API presence. `observedSupport` classifies the stronger observed worker, storage, stream and decompression checks under equivalent support categories; differences are informative and not silently collapsed. JSPI is feature presence, not a working guest; BroadcastChannel is presence, not cross-context communication. A successful one-pixel WebGL2 test is not a mounted scene, hardware acceleration, native editor, release capture or offline proof. This reads the live authored predicate, not a particular captured release predicate.

Test-driven evidence: the initial test failed on the missing classifier (`20261228T202324625Z-35839-cu9duq`); the final neutral JSON fixture covers full, unsaved, individual startup failures and graphics-only absence. The classifier and actual authored predicate each agree with independently expressed Ajv JSON Schema checks (27 assertions; `20261228T202525874Z-41099-dc8uee`). Node syntax check of the probe passed `20261228T202506069Z-40224-vou7xb`; a Bun isolated transpile of the probe and TS wrapper passed `20261228T202419916Z-38415-7pwbgi` before the small final optional-global change, which was subsequently syntax checked. Invalid engine was refused before capacity and browser creation. No project build, browser launch, server run or production-source edit was performed. Actual cross-browser behavior and launcher compatibility remain unverified until the owned commands execute.

## WebKit evaluation repair

Managed WebKit session 36720 reached browser evaluation but failed because Playwright invoked the authored predicate with an undefined argument. The probe now passes an expression containing that same self-contained predicate and calls it with the browser realm window. A Node VM regression evaluates the exact generated expression and compares the authored direct result; it failed before the helper was added (`20261228T202728153Z-46585-x8l08f`) and passed with the neutral Ajv fixture (2 tests, 29 assertions; `20261228T202741783Z-47059-3qhejy`). Node syntax check passed `20261228T202741786Z-47060-ksdeto`. No browser or project build was run by this repair; an owned WebKit rerun is still needed.

## First real capability results

Chromium 156.0.8078.4, Firefox 157.0 and WebKit 27.2 all reported full authored and observed startup support in the disposable loopback probe. Real module-worker boot, Wasm streaming and gzip decompression, IndexedDB and Web Locks, and WebGL2 pixel readback passed in each. The JSPI functions and BroadcastChannel were present in each. The Firefox run used its private ticket-local application data. The first WebKit attempt exposed an error in the probe, which omitted the browser window argument to the imported predicate. The probe now passes the actual window through its serialization boundary and the managed rerun passed. These are prerequisite checks; native editors and saved-document recovery still need the exact release browser tests on these engines.

[Chromium log](🗑️generated/native-cap-chromium-2034.log) [Firefox log](🗑️generated/native-cap-firefox-2028.log) [WebKit rerun log](🗑️generated/native-cap-webkit-rerun-2027.log) [2D launcher](native-2d-browser-selection-2026-12-28.md) [3D proof boundary](canonical-release-browser-acceptance-2026-12-28.md)
