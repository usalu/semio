# Site 3D capability handoff

The full Procedural site now checks the same WebGL 2 context capability used by the React World3dHost, and its English and German landing messages give actionable hardware-acceleration and browser advice. The openable editor still owns its runtime fallback. The explicit empty trial skips the probe, so the standalone SVG preview creates no extra graphics context. This is a 3D view check and makes no claim that every other editor function is independent of WebGPU.

Flow's browser surface source at `🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🕸️wasm/🖼️surface-presentation/🦀️.rs:34` attempts WebGPU and describes the 2D replay fallback. A bounded source scan of `🧰️framework/🔨️modules/🧮️math` and the Procedural plugin found no WebGPU references; this is not a full Math execution proof.

Changed paths under `🏢️semio-tech/🎡️play/🔨️modules/🌀️procedural-site`: `🟦️.tsx`, `⚛️site.tsx`, `🔣️.json`, `🖼️preview/🎮️capability/🟦️.ts`, `🧪️tests/⚛️site.test.tsx`, and the language-neutral `🧪️tests/🧫️fixtures/3d-capability.json`. The neutral rows cover available and unavailable WebGL, both languages, and empty trial. The actual shared WebGL probe is connected to React Testing Library and jsdom with a stubbed browser canvas; the test does not claim a real hardware context. The prior storage warning remains tested and thrown probes fail closed.

The initial test-first run failed because the new owner was absent, receipt `20261228T094432305Z-5557-salj6g`. The final scoped React site run passed 34 tests, receipt `20261228T094640279Z-25033-5o7xre`. TypeScript transpilation syntax and JSON parse checks passed, receipt `20261228T094709596Z-28755-0t539h`; this is not full type checking. No browser, native compilation, build, or mounted full editor proof was run.
