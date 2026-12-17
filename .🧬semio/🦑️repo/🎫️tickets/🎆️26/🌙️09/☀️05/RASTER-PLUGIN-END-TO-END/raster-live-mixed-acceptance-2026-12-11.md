# Renderer and Held Raster Mixed Integration

The ticket runner `raster-live-mixed-acceptance-2026-12-11.py` combines a managed WGPU renderer publication with held Raster guest and fonts cut `45ee4df2e9a7107cc1e9818c319092c86a514c7a2ac80fedc9262abb17c31260`. This is a mixed integration, not a single-cut standard playground build.

For the normal renderer after managed run `20261211T024750153Z-17518-2fn5kr` succeeds, supply its real `semio-wasm-provenance/<nonce>/wasm.json`:

```
repo tools exec --light python -- -u .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END/raster-live-mixed-acceptance-2026-12-11.py --renderer-receipt <exact-wasm.json> --editor-png
```

For an alternative full managed Raster playground still running after its held renderer publishes, add `--builder-run <run-id> --renderer-cut <full-cut-digest>` and supply that renderer receipt. The held mode checks receipt source-cut digest. It does not claim the full playground completed. The server uses the requested held renderer while guest and fonts retain the cut above.

The runner checks managed publication log, receipt time bounds, retained compiler observation hash and both current published JS/Wasm hashes. It verifies the Raster guest source receipt and exact core hash `013bbd6453acbe82a877589e15c6fbceaa1f7bce1d656f7976ca67c4f10596e0`, starts the existing mixed server, waits for its readiness message and HTTP response, then verifies renderer, guest and static bootstrap HTTP bytes. The existing attestor still enforces previously captured bootstrap and worker hashes, so changes there fail closed.

Checks run serially: unedited Viewer switch with a 90-second switch limit, edited Viewer switch and Editor return with a 600-second limit each, optional Editor PNG baseline, then frame transport close. Tests continue after individual failure and aggregate return codes. The Viewer witness checks visible palette overlap in both Viewer panes and checks the edited image ID in both Editor panes after returning; it does not independently expose the image ID in Viewer. The close probe uses diagnostic instrumentation. Server output goes to ticket generated storage. No browser, server or build was launched while preparing this runner.

Receipt time and publication/hash checks identify a fresh matching managed publication, but do not by themselves prove unique causal ownership if another renderer build publishes identical bytes concurrently. Keep renderer publication serial during acceptance. Renderer output and served payload are rehashed before browser checks, but no publication lock is held for their duration.

## Direct launcher receipt adaptation

For a direct root operation, pass `--builder-observation <observation.json> --renderer-cut <full-cut-digest>` with the same compiler receipt. The observation records the actual command, PID, operating-system process start time and hash of the available original console output from its command session. The runner requires the exact source-cut and renderer publication lines together with the existing receipt and output checks. It labels the evidence as a direct process observation. The receipt and console still provide independent evidence of a matching product, with the same concurrency limit described above.

The direct owner PID 51186 was observed starting at 03:01:17 UTC through the managed root command. Its built-in TypeScript gate admitted a real 768 MB reservation, and the renderer used Cargo's owned compilation lane `pad718a`. Run `20261211T030426129Z-55166-zbsndb` checked parser syntax and rejected missing publication evidence and conflicting builder source options. The live held overlay matched the six scoped renderer and close-gate test paths byte for byte in `20261211T030931935Z-64100-7y1rp2`. The `--verify-only` option validates receipt and file provenance without starting Chrome.

The renderer published from cut `bb4b32032c4ef5b494c81f7f9594cb8d634b6a6d307f0f8d61deba7b7c934379`. The direct console identifies the same source root in the compiler's crate lines, and the compiler receipt independently provides the complete digest. Receipt preflight passed in `20261211T031216062Z-67037-4xjl02`. The published renderer Wasm SHA-256 is `ab4610f017fdc46a754cca827bc16e68d19147f17a8786e624e80dc368a44e5b`. After the preflight the direct builder stopped before duplicate guest compilation in `20261211T031250939Z-67713-pwitas`. The matching held guest supplied the Browser trial after renderer publication.

The first acceptance launch waited for the installed native Bun ingress. The test server now uses the same governed TypeScript root reservation as the direct build. The Cargo lane retired its compiler receipt after the verified preflight. The retry used the existing successful preflight record, rehashed both published renderer files and the held Raster guest, and verified the served payload in `20261211T031457592Z-69821-u3wcey`. The baseline timed out at the old visible Editor frame after the Viewer session published and refreshed.

The next smoke process captures renderer close census lines and limits diagnostic observation to the remaining test deadline. It also checks the exact source image key in both Viewer scene documents and requires both Editor scene surfaces for the round-trip witness. The revised test transpiled in `20261211T032328495Z-79681-oxt7rg`.

The edited trial on cut `bb4b32032c4e` changed the source image to `image-e2403ec2d0e77c4e`, loaded the Viewer archive and reached shell publication and refresh. Both role switch trials then timed out with the Editor still visible. The final visible chrome generations were 4 without edits and 13 with edits. Neither failure dump contained a parked close census. The frame transport close trial completed with a `closed` event after Demo switched to Emblem. The exact browser worker wake clause, early renderer diagnostics and reformatted DSL fixture match the new held overlay `7c09d529be24` in `20261211T032658943Z-84750-3id70b`.

The next renderer published from cut `e3890794c71461c23a6bf15ed6b25e570bf9e24b10648ac0735ec25b87c34ed1`. Its eight selected files matched the live source in `20261211T035049090Z-18511-54vfi0`. The compiler receipt, its observation and the raw Wasm hash were verified and captured in `20261211T040017006Z-38274-kliv0v`. The published renderer Wasm SHA-256 is `0b1018794271c9c4bc2e87d2b5c3fc413e542fe87462032c64349ffbf50ca31c`. Preflight passed in `20261211T040746360Z-52982-zwnyib`, and the Chrome run with the exact held Raster guest started in `20261211T040754471Z-53071-ow9ja9`.
