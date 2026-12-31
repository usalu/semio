# Native Vite publication handoff

The 3D build produced and published its Vite output, but the outer native site generation collector received no live publication proof. `runNativeBrowserSiteV1` supplied proof and verified-core callbacks to `LocalSiteBuildScript.runWithNativeGenerationsV1`; the distribution method accepted only the earlier arguments and dropped both callbacks. Vite therefore had no `onPublished` callback, and the verified browser core observation would also have been absent at the next gate.

The distribution script now carries the typed, invocation-bound Vite proof callback through to `buildViteArtifact` and forwards verified cores from the held `withLocalSiteBrowserGroupV1` scope to the coordinator. The generation collector and its ownership and receipt checks are unchanged.

The existing `native-handoff.test.ts` failed before the repair because the publication callback was missing. It passed afterward via `repo tools exec --light bun -- test`: one test, five assertions, including the callback handoff and a SQLite-checked source boundary for both forwarding sites. A full production build is being coordinated separately; no artifact was fabricated or collector check relaxed.

Changed source: `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/📜️script.ts`.


## Concurrent refactor reconciliation

A later shared distribution refactor reintroduced the omission and changed Vite's publication callback to expose only the inspected generation. The 2D build reproduced the same missing-proof failure. Vite now passes both its inspected generation and the original live proof during the publisher callback. The native site forwards the proof and held core observations; a regular non-local release continues to capture the generation and emit its browser-artifact receipt. Prototype and local-bundle modes do not emit that regular receipt.

The stale native-handoff test reproduced the missing callback before the merge. After reconciliation, it and a behavioral test of both observer branches, plus the existing Ajv browser-artifact receipt test, passed: three tests, 13 assertions. The initial inline fix at 04:26:14 UTC and the extracted branch-selection version at 04:26:58 UTC have equivalent callback behavior; only tests changed afterward. The production builds remain under coordinator verification.

Additional changed files: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🌐️vite/🟦️.ts` and `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🧪️tests/🎯️selection/native-handoff.test.ts`.
