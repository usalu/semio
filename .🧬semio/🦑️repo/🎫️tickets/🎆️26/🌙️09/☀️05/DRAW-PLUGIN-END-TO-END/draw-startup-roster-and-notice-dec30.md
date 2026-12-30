# Draw startup roster and launcher lifecycle

The canonical production pack now derives Draw's startup binding and WASM cores from the held component and transpile evidence. It requires the exact core set, checks the binding against the original before rewrite, and verifies the staged decoded identities and startup membership before issuing a promotion receipt. The independent Pages verifier checks the same startup membership against actual staged bytes. This makes the initial core transfer part of the existing verified, cancellable startup download. It does not measure a first-visit speedup.

The controlled Vite release staged and promoted successfully, and installed-byte verification passed. A changed compressed core was refused before receipt publication. The focused startup test covers raw and precompressed core inputs, wrong identity, missing and extra cores, runtime binding mutation, and unexpected staged content.

The launcher previously kept a 400 ms theme-polling timer active with its notice detached. It now owns one timer while a notice is displayed and clears it when the notice closes. The regression initially failed with a timer on an idle launcher, then passed across repeated show, update, and hide. The focused boot and release suite passed 11 tests. The controlled promotion was rerun with the updated launcher.

The exact remote Cargo error still has no source span in the available result. Its recorded worker run ID is `20261230T002636891Z-17072-rs7gv8`. The fleet mesh service log does not expose that run's full compiler output. The official WASM and frontend producers remain in host admission. No production Pages artifact was installed.

After the library import cancellation changes, the isolated Vite probe compiled and independently verified all ten selected authored inputs and 10 output chunks. The probe leaves dependencies external. The mounted library and store tests are recorded in [the import cancellation report](library-cancel-import-dec30.md). The Pages checkout remains at preview version `7ab3157cb4d5c4a35cec3f868c097baeac0799fe54b4ff452a0ce70caad09c20`.
