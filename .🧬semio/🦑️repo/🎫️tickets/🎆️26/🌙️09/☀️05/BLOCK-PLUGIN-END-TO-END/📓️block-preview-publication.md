# Signed Block preview publication refusal

`requestedMeshPreviewV1` previously swallowed a synchronous publication exception or rejected a retired slot without telling `signedOriginalMeshPreviewV1`. The latter consequently returned success for the final provisional GLB page, so the signed exchange repeated `Complete` with preview enabled even though no preview was displayed. The neutral `signed-preview.cases.json` case reproduced this (`20270101T135011928Z-87981-do47o8`): expected complete preview offers `[true,true,false]`, got `[true,true,true]`.

The requested preview owner now reports whether its exact publication was accepted and remains current, and the signed receiver returns that result. Existing signed exchange behavior then declines only the preview and continues the original import. Retirement while publishing clears that exact publication and reports refusal. The test fixture now uses the current app-channel version constant rather than a stale baked version.

Fourteen focused signed and ordinary preview tests passed (`20270101T135047752Z-90420-omowp1`), using the actual signed transfer machinery and glTF-Transform as independent geometry reader. The added test exercises a synchronous renderer admission exception; it does not prove that a later asynchronous GPU/mesh decode failure is reported back to the original media job. No mounted WASM or Chrome run was performed.


## Signed handoff channel consistency

The managed browser regression exposed a genuine WIP mismatch: the current Rust app-channel `CHANNEL_VERSION`, TypeScript runtime `APP_CHANNEL_VERSION`, shared cross-language pin and media-export wire fixture all specify 29, while the signed action-handoff schema and its main neutral fixture specified 30. The Store dispatcher fixture already used 29. The handoff schema and fixture now match the coherent live v29 peers; unrelated schema constraints remain intact, and no dual-version admission was added. A new Ajv/parser law checks the schema, runtime, native pin and fixture and rejects the next version. The previously added signed preview test now consumes the fixture directly without overriding its version.

The new alignment law failed before the change (`20270101T135810648Z-21029-gyhdzt`); 29 focused original-media, signed-preview and shared wire tests passed afterward (`20270101T135835023Z-22843-kvl8xm`). The coordinator's broad managed rerun passed 118 tests over 13 files (`20270101T135840223Z-23159-aw9uxl`). A targeted search of action-handoff and Store dispatcher sources found no remaining direct `appChannelVersion` 30 issuer in that scope. This is source-level validation; native binaries were not rebuilt here.


## Pending file-read cancellation

A provisional World mesh whose `File.arrayBuffer()` never settled kept its preview task pending after its viewport was retired. The new neutral pending-read fixture reproduced that wait (`20270101T140226212Z-40080-1e0r0c`). `openPendingWorldSurfaceV1` now races the read with the exact abort signal, removes the abort listener on settlement and refuses before decoding if the read later finishes. This does not cancel the underlying browser File read, which exposes no abort API.

Four scoped World and owner tests passed (`20270101T140327982Z-44277-diydjn`), including prompt rejection, no late GLB decode, exact publication ownership, independent Three GLTFLoader geometry comparison and one-time surface disposal. This is a Bun renderer test, not a mounted Chrome or WASM run.


## Repeated channel drift

The later broad run `20270101T140445161Z-49574-3pxt4i` failed after the shared action-handoff schema and main fixture were again changed to version 30, while the actual Rust channel, TypeScript channel and shared pin remained 29. The mismatch was independently reproduced (`20270101T140624067Z-56525-32wagn`); PendingWorld tests passed in that same run. Restoring those two surfaces to v29 produced 30 passing focused original-media, Store dispatcher, signed preview and PendingWorld tests (`20270101T140642906Z-57950-vi5w8a`). The source files read back as 29 afterward. Another shared writer or replica can reintroduce the drift; check the alignment law immediately before a build.


## Pending decoder cancellation

An unresolved Three GLB decode likewise kept a retired viewport's preview promise pending. The added neutral fixture reproduced this (`20270101T140912752Z-68561-n5pzqh`). The preview now settles on the abort signal and retains a continuation that disposes any late decoded surface; a decoder that never settles may still retain its own internal work because Three exposes no cancellation API.

Five focused World/owner tests passed (`20270101T141014041Z-72504-terrgo`), including prompt cancellation, exactly-once disposal of late geometry, material and texture, file-read cancellation, and independent Three GLTFLoader comparison. No Chrome or mounted WASM claim is made.


## Pending publication observers and cancellation

A throwing observer could leave a preview in the window slot with no retirement handle. A duplicate unsubscribe from an old slot could delete its successor. Publication observers now retain separate subscription identities, are notified from one current generation, and cannot block other observers if they throw. The slot tests covered reentrant replacement and independent subscriptions of the same callback. The ownership fixture produced four failures in 20270101T142240515Z-24326-iq00ij before the change and all five tests passed in 20270101T142300728Z-25664-dxini8.

The signed exchange now stops waiting if its exact picker signals cancellation while an optional preview receiver is pending. A late receiver result cannot resume the canceled crossing or report progress. The test drives the actual picker, mailbox exchange, Store transfer reducer, and independently generated glTF bytes. The bounded red harness showed that cancellation used to depend on the receiver's fallback in 20270101T142452097Z-33580-mpf2lb. The green run 20270101T142506189Z-34452-5clgtq sent the actor cancel before fallback and covered the previous failure cases. A receiver without an owning task is not offered preview bytes.

A retired issuing window now explicitly refuses the preview before publication, or releases and refuses if it closes during the publication call. The exact window-mount tests failed with a false cleanup handle in 20270101T142622905Z-40186-n1n29m. The full focused group passed 130 tests across 16 files after the changes in 20270101T142654988Z-42393-115vyp, with the signed preflight stable before and after the test. The closed-window vector confirms the signed actor continues the original import with preview disabled.

The mounted action schema and vectors had separately reverted to 30 while the shared pin and both hosts stayed on 29. They were reconciled to the live pin again. Authenticated checks found the v30 pair on m10, m14, m15 and m18 and the reconciled pair on m21 and the local host in 20270101T142528352Z-36104-ziqjy5. Available peer logs did not identify a per-path writer, and replication settings were left alone.

The committed GLB render callback is tracked separately in the committed GLB draw report. It observes actual renderer submission and retains its exact source in memory. An operation-scoped committed-surface witness and a mounted presentation test are still required for visual handoff. No new Pages candidate was verified here.

The normal React document-load Vitest suite also passed all 76 cases in 20270101T142809468Z-47623-4lpas8. The app-channel codec and document-pack adapter passed 98 cases in 20270101T142917537Z-52301-uradt1 with preflight checks on both sides. A separate attempt at the WGPU browser media Vitest file under Bun was invalid for its DOM and mocking APIs, so it was excluded from that codec rerun. The registered WGPU browser verification is still queued. A further peer rewrite was detected just before 20270101T142809468Z-47622-ee7giw; its mounted schema and vectors were restored again before the green codec run. This remains a shared replica defect.
