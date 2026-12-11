# React Raster Pixel Audit

The observed black output is not attributable to a single cause from source alone. The console error concerning an external Instance is not attributed to RasterSession by the evidence inspected.

## Handoff and failure paths

- Paint2dHost/🟦️.tsx:350–391 synchronizes document and assets then requests a frame. Lines 353–359 swallow document synchronization exceptions and return before uploading assets or painting. Lines 361–369 swallow upload exceptions but record assets as synchronized, preventing retries until the JSON changes. These behaviors are certain; whether either occurred is unproven.
- Paint2dHost/🟦️.tsx:833–874 silently catches attachCanvas rejections. An attach failure prevents the post-attach paint; the separate four-second readiness check loses the actual error.
- surface/🎨️paint/🌐️wasm-session/🦀️.rs:24–40,109–112 drops the frame gate presentation result and returns only composite-pending status. canvas/🎬️scene/🖥️gpu-session/🦀️.rs:71–104 returns false for a missing surface, timeout, occlusion, or repeated outdated texture. A failed presentation can remain dirty without a retry once compositing is no longer pending. The observed run has not established that a presentation failed.
- surface/🎨️paint/🖥️raster-host/🦀️.rs:308–335,366–368 advances scene work and draws the composited image only when both output and image exist; otherwise it emits selection chrome but no image. A successfully presented frame therefore does not prove a composite was available.
- WasmSessionLoader/🟦️.tsx:72–81 gets surface bindings from the installed port, awaits the module default initializer and runtime assets, then constructs RasterSession. The development composition root 🧑‍💻dev/🪝️host-ports/🕸️wasm-bindings/🟦️.ts imports @semio-tech/framework-surface-rs; the deployed URL is bundler-generated and was not established from source. Paint2dHost:324–331 has no rejection handler on createRasterSession, so a failed module import or initialization becomes an unhandled promise rejection and leaves the noop session in place.

Capture document sync, image upload and attach exceptions; GPU ready/presentation result; and composite output/image presence to distinguish these paths.
