# Hub Cargo Receipt Import Recovery

The terminal Hub child log reported a missing `cargoComponentInvocationInputsV1` export from the Cargo native-build receipt. On inspection, the authoritative `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧾️receipt/🟦️.ts` now exports the function and the TypeScript package receipt façade reexports it. The OS component-receipt consumer imports that façade. This repair appeared concurrently; no source was changed in this audit.

A registered lightweight Bun process imported both the precise DevScript façade loaded by the workspace root script and the actual OS component-receipt consumer in one process. It exited 0; DevScript resolved as a function and the consumer's exports loaded. This confirms import readiness on the current checkout, not a Hub launch or production readiness verdict. No build was started.
