# Draw pencil latency on native WebGPU

The first corrected preview `ef6e014ce18309b27ecdea8d745e50d77439267eaf6ad9225b580ac3582b452f` completed 20 nine-point pencil strokes in Chrome 160 on the real Apple Metal 3 adapter. The viewport was 1440 × 900 at DPR 1. This loopback run shared the machine with active builds and other browser checks.

The elapsed time from pointer release to visible layer-count update was 693 ms median, 846 ms at the 95th percentile and 908 ms maximum. The corresponding next animation frame was 694, 847 and 910 ms. These measurements track the committed layer status and its following frame. The paint shown while drawing has different timing.

An opt-in trace of six additional strokes showed two unsettled pointer-move actions and repeated full shell refreshes in several release intervals. For example, stroke 3 still dispatched two moves 66 ms and 206 ms after pointer release. The pointer-up invocation began 473 ms after release. Full refreshes around those actions requested both the canvas and four contribution sections, then applied the final projection at 696 ms. Nested trace spans overlap and their durations cannot be added to compute the total.

The matched control and canvas-only experiment used the owned Vite bundle served directly. Both variants used the same Playwright routes and worker setting and completed all 20 strokes. The control recorded 710 ms median, 1,013 ms p95 and 1,047 ms maximum. The scoped experiment recorded 670 ms median, 764 ms p95 and 770 ms maximum. Each arm ran once while other jobs were active. The difference establishes a practical lead and does not isolate a repeatable speedup under fixed host load.

The Draw gesture owner now sends the existing partial refresh scope for sketch movement that would otherwise request a full refresh. Stroke completion retains its existing full publication, so it also updates the layers and inspector. The native gesture fixture checks the canvas-only scope and absence of an edit during the preview. The current diagnostic guest predates this source change. Native compilation and measurement of the actual resulting distribution remain pending.
