# fdfe channel-28 release/session safety audit

Read-only audit, 2026-12-27. No build or source changes.

## Post-link delivery

The release driver’s `components describe layout --profile release --facet browser` is the authoritative component pass. Its post-link stages are `describe → transpile → wasm-opt → probe → publish`; publication is receipt-bound and writes the managed Layout browser module product (Wasm, interfaces, bridge and descriptor pair). This produces the component bytes and descriptor provenance, but it does not by itself create the prepared app session consumed by the new Layout browser entry.

The retained distribution path in `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/📜️script.ts` proves the dependency:

- `runWithReceivedPlaygroundV1` calls `readBuildCutPlaygroundSessionV1`, selects production browser components from the session projection, and includes the session artifact plus every selected module product as Vite `artifactInputs`.
- A retained `build ... --source-cut=<full digest>` calls `readPinnedPlaygroundSessionV1(...)`; it fails with `Exact session input pin required` if no exact managed session exists.
- It passes the session artifact path and exact digests to `buildViteArtifact` as `expectedArtifactDigests`, so a stale live registry/session cannot silently satisfy the build.

## Is a separate session stage required?

Yes. The Layout stage wrapper’s `stage-layout-release-session` runs catalogue generation followed by `registry script session layout`; this is the stage that publishes the pinned session projection that retained Vite reads. `components describe` alone only publishes the component/module and descriptor provenance. The generated generic `playgrounds.json` is not a substitute for the pinned session artifact.

For the exact fdfe source cut `/Users/ueli/.l/3f08/c/fdfe09c3d889`, the safe sequence is:

1. Complete `components describe layout --profile release --facet browser` against the fdfe cut and confirm the managed Layout receipt/descriptor parity.
2. Run the existing `stage-layout-release-session` task so catalogue generation and `session layout` publish the matching session projection after the component publication.
3. Run retained `build-layout-react-release --source-cut=<full fdfe source digest>`; verify its session pin, component selection, and Vite receipt all carry the same source/session digests.

If the live registry is stale (for example descriptor channel 27 while host channel is 28), do not build against its generic catalogue. Re-run the authored session stage from the channel-28 source/managed products, then let `readPinnedPlaygroundSessionV1` and `expectedArtifactDigests` reject any mismatched session. The prepared Layout entry additionally requires session `variant=layout`, `hostMode=false`, `registryPluginId=layout`, matching `defaultAppId`, and exact `/🔌️plugin-modules/📏️layout/🌉️bridge.js` guest metadata.
