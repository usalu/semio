# Firefox and Chromium renderer evidence

V11 includes a Process Viewer WASI change and a React World3d host change. The held source and published component receipts prove the WASI side. Both browser harnesses now require evidence from V11's separate renderer input manifest.

Firefox records the proof on the mounted Viewer scenario and fails on the previously observed dropped `setHover` and `worldPick` diagnostics, including a warning. Chromium records the same renderer proof during Editor's trusted reorder scenario. The Chromium scenario continues to prove Editor behavior.

Each proof records three exact same-origin module URLs from browser resource timing, their transformed JavaScript hashes, and the renderer input manifest hash. The archive checks local input bytes before navigation and before and after the proof, and verifies transformed bytes using the already observed URLs. This captures browser resource evidence and an independent served transform check. Vite rewrites `undefined` to `void 0` in the actual preview; the signature comparison recognizes both spellings.

The Node proof tests passed with missing and wrong-origin requests, stale transforms, and manifest and input drift. Bun parsed both browser entry points. The grouped guard tests and eight Chromium controller tests passed. A standalone live transform preflight from port 6022 returned all three patched modules. V11 has not yet produced browser results.

The V11 cold, Chromium, and mounted Viewer controllers are now active. The new native Viewer archive partition is also active because the V10 native partition captured a source snapshot before the Viewer scene change. The V11 source owner has not written a sealed-source receipt. The controller and source holder were still alive after the advisory 300-second threshold, with a new queue heartbeat at 363 seconds.
