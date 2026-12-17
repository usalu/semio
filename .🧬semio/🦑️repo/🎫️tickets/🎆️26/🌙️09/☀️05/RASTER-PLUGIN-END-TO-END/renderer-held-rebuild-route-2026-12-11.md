# Held Renderer Rebuild Route

The supported held route remains:

```sh
SEMIO_LANGUAGE=en SEMIO_OFFLOAD=never SEMIO_FLEET_FETCH=off repo ./📜️script.ts dev playground raster wgpu prototype --source-cut
``

The prepared playground captures a joint guest/renderer source selection and requires the original invocation and issued cut control. It builds and verifies the WGPU renderer before browser support, boot guest, fonts and activation. The renderer publication log names the cut-scoped browser files; the full prepared source roster appears only after the remaining preparation. A partial renderer publication does not establish a completed held launch. Verify the source digest, receipt and file hashes before using it with an older guest; that combination is mixed evidence.

A retained exact full digest can be requested with `--source-cut=<full-retained-digest>` only when the retained checkout and full preparation validation exist; it cannot represent a subsequent source edit. No supported renderer-only command with held cut authority was identified. The independent graph-backed `SEMIO_LANGUAGE=en SEMIO_BUILD_MODE=prototype SEMIO_OFFLOAD=never CARGO_INCREMENTAL=0 repo run @semio-tech/framework-renderer-wgpu:wasm:prototype --exclude-dependencies` publishes the renderer from the live workspace, without a held playground cut. The light wrapper has previously encountered grant mismatch; do not lower or bypass grants.

Bounded prior launcher 51186 recorded Cargo wall 184.720 s for 1,163 units and renderer publication after an exclusive renderer phase observed at 359 s; source capture, admission and later guest work are additional, so these are observations rather than a forecast. At inspection launcher 62720 had reported the renderer Cargo build still running after 160 s; no publication was in that bounded log then. Source confirms the prepared renderer call precedes support and boot guest. Do not start a parallel rebuild merely to measure it.

Evidence: playground prepared orchestrator `🎛️commands/🛠️dev/🎮️playground/📸️prepared/🟦️.ts` lines 48–89; held renderer verifier `🎮️playground/🟦️.ts` around lines 278–365; ticket notes `🔎️wgpu-renderer-only-rebuild.md` and `wgpu-build-admission-audit-2026-12-10.md`; bounded local launcher logs `🗑️generated/raster-direct-renderer-51186.log` and `raster-direct-renderer-62720.log`. No compiler or browser was launched during this review.
