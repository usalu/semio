# Chart readouts follow the live camera

The mounted Canvas2dHost readout now subscribes to the same observed camera the view owner uses. One animation frame resolves bursts of camera changes against the latest camera. A stationary mouse pointer resamples the plot after a pan, zoom or view adoption. A pinned touch or keyboard cursor stays tied to the selected plot sample while its marker moves. Leaving the surface or beginning a gesture retires remembered hover coordinates. Unmounting unsubscribes and cancels pending frame work.

The language-neutral camera fixture covers a stationary January hover, panning to February at the same pointer coordinate, going beyond the plot, returning, pointer leave and a touch-pinned February value whose marker follows the camera. D3 independently verified the closest horizontal sample and the test checks the coordinate transform, exact localized values, frame coalescing, cleanup and slider text.

- The focused mounted renderer test reproduced stale January hover after the view moved to February in `20261230T183554941Z-7795-aipry3`.
- After changing the mounted readout, the current registered renderer passed 74 tests across the chart, ordered lookup, quiet-input and complete host touch files in `20261230T183644112Z-9593-ok9jp0`.
- The live publisher source check passed with app channel 29 in `20261230T183712121Z-10413-r5tvnu`.

The behavior was verified with the mounted renderer, real observed camera and deterministic frame callbacks in the DOM test harness. Candidate-browser camera interaction and the optimized build remain pending.
