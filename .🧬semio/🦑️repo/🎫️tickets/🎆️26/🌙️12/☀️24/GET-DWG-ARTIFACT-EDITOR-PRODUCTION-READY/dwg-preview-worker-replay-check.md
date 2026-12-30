# DWG preview and worker replay spot check

Read-only comparison against captured native checkout `72665adf448a`. No additional severe replay was established in this bounded scope.

The live AC1024 editor `👻️preview`, `📌️panels`, `🕹️interaction` and `🧠️session` non-test Rust/TypeScript/JSON files were byte-identical to their corresponding captured files at inspection. This includes the existing Layers UI; the proposed layer-linetype control remains separate and was not claimed to exist. The actively owned editor root was deliberately excluded.

For worker initialization, scanned non-test Rust/TypeScript/JSON files containing “worker” or “initializer” in the Vite builder, plugin runtime, framework 2D and framework UI roots. Every matching live file with a corresponding captured file was byte-identical to the capture. This does not prove that the captured version is correct, cover live-only/cut-only or generated files, or establish browser-worker boot. In particular it is not evidence that a different future browser cut contains the same content. No native build or browser was started.
