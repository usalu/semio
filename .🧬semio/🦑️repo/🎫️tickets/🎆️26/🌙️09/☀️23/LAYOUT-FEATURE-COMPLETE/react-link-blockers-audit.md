# React link blockers: worker capability and scoped proxy

Read-only audit, 2026-12-27. No product files were changed.

## Confirmed worker seam

The live hub source imports and calls `ensurePluginWorkerV1` from:

`🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🌎️hub-source/🟦️.ts`

The canonical adjacent capability module is:

`🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🌎️hub-source/👷️capability/🟦️.ts`

It currently exports only `PLUGIN_WORKER_CAPABILITY_V1 = request.const`; it does not export or define `ensurePluginWorkerV1`. The same absence was found in the retained C44/fdfe source cuts. This is an incomplete source closure/linker seam, not evidence for inventing a replacement API.

The worker protocol itself is authoritative in `👷️service-worker/🟦️.ts` and its capability fixture/test: the capability string is `semio.plugin-module-store.capability.v1`; the service worker accepts that string on the first transferred `MessagePort` and replies with boolean `true`. The repair must restore the arrived canonical `ensurePluginWorkerV1` implementation and preserve its caller signature `(serviceWorker, storeWorkerUrl, deadlineMs)` and this probe protocol. Do not add a guessed security boundary or shim.

## Confirmed scoped-proxy seam

The canonical implementation and schema are present together at:

`.../hub-source/🛰️scoped-proxy/🟦️.ts`

`.../hub-source/🛰️scoped-proxy/🧬️schema/🔣️.json`

The exported factory is `createScopedTrustedModuleProxyV1(options)` with `hubOrigin`, `uiOrigin`, and `readScope(signal)`. Its policy mount is `/_semio/hub/trusted-catalog/plugin-modules`; the scope is exactly `{ revision: 64-hex string, pluginIds: unique lowercase ids }`. It validates origin/method/path and verifies index, bundle, and file hashes against the issued scope.

The canonical WGPU caller in `.../wgpu/🌐️server/🎫️issued-scope/🟦️.ts` delegates requests under that mount to the factory-produced proxy and serves the separate scope response `{ revision, pluginIds, hubOrigin }`. Therefore a linker error for the “scoped proxy schema” indicates that the source snapshot omitted/broke the canonical schema import path. The narrow repair is to admit the existing `🧬️schema/🔣️.json` with its module and preserve the existing WGPU caller; do not create an alternate proxy contract.

## Action

Editor/linker should repair the source snapshot/module closure so these canonical files arrive together. For `ensurePluginWorkerV1`, wait for the authoritative implementation to arrive (none exists in current or retained cuts); only then type-check its existing consumer and worker capability test. The current evidence supports a source-sync omission, not a product-level protocol redesign.
