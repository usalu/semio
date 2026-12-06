# React held renderer producer refusal

`🗑️generated/raster-react-contained-storage-retry-20261205T1306Z.log:20427` reports `Undeclared original Repo build selection` (reference `a21ea804`); line 22812 propagates the failure as `@semio-tech/framework-editor-rs:wasm`. The earlier storage admission refusal at line 10495 was retried and is not the final error.

`⚡️caching/🌐️vite/📥️inputs/🏭️producers/🟦️.ts:7–8` schedules missing inputs with `runRepositoryCommand(invocation, repo, [run,target], ...)`. The exact selection must be present in issued caller launches under `🏗️build/📥️caller/🪪️owned/🟦️.ts:12`. React serve requests source-cut products in `💻️os/🔨️modules/🧑‍💻dev/♻️activation/🌐️serve/🟦️.ts:149`; the held playground preparation `🎛️commands/🛠️dev/🎮️playground/📸️prepared/🟦️.ts:67–86` prepares renderer engines only for gis2d, and current prepared policy accepts gis2d/layout but not Raster. The evidence supports missing Raster prepared renderer admission as the route to this fallback; exact issued launch details and reference trace were not recovered.

Recommended next action: add Raster to the canonical prepared renderer request, preparation call sites and coverage, then use the normal held launcher. Do not bypass caller authorization or represent a live artifact as held.
