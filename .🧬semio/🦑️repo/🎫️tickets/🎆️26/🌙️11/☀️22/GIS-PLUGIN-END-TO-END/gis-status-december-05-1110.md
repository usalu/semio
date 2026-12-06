# GIS Status on December 5 at 11:10 UTC

## Progress and timing

The standalone GIS2D preview has published Surface, Editor and node graph packages from `ba6c481cd544`, passed all six Surface browser tests on the actual WASM package, published its browser shims and shard worker, and started the native descriptor emitter. It still needs GIS and Stdio component completion, retained activation, Vite readiness and a painted tile frame in Chrome.

The signed Hub restarted to load the repaired browser actor policy and captured `6180e6413775`. At the latest sample it had emitted 411 Cargo artifact events in roughly 500 seconds, with a temporary host memory guard wait. The end-to-end ticket remains open. Prior release runs took hours to reach the Map and Terrain milestones. Component cache reuse, source stability, admission and final linking still prevent a reliable time for the signed browser result.

## Problems and fixes

Earlier signed attempts lost live-source agreement during edits. Scoped source custody now frees holds from retired attempts. The standalone preview uses a retained cut and prepares its pinned host tools automatically, with actual fleet restores of wasm-pack and wasm-bindgen. I corrected the captured native child invocation envelope and the explicit test path used inside the cut. The signed actor policy now agrees with the installed and locked JCO toolchain. Focused tests and a tiny real JCO component smoke passed. The full actor, signed catalog and native Viewer acceptance still need their own runs.

## Resources

Two owned native build paths are active under the 16 GiB host’s normal memory floor and Warden. Terra High agents handled execution changes and Terra Low agents handled independent audits. The fleet restored both pinned tool packages. A candidate launcher enabled the native Viewer request to reach worker selection. The last attempt returned queue timeouts and no-idle-machine refusals without an executed result.

## Development speed

See `development-speed-december-03.md` for measured cache and source-closure results. Preserve reusable compiler lanes and external tool receipts, run selected-cut acceptance against one scoped immutable source, bind the actual Host and declared packages into phase certificates, and keep the live-deployment freshness check at publication. Report queue, execution, cache and transfer times separately.
