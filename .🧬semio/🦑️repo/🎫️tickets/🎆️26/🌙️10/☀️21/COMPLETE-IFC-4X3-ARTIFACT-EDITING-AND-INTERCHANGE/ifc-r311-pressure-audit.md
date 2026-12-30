# R310–R311 paired IFC open and draft audit

Three interleaved fresh Chromium 156.0.8078.4 pages per candidate, on the same machine and local static-site host, used exact raw inventories R310 552025ebd1fdce321dbed5e59146ba09be240933e3f644559d151e74c485d819 and R311 86acc1bdb5e72a193a85303252fa9fcd7e54456ff3f0b938e7b59478a28806ca. Inventory hashes were checked before and after the benchmark. Sequence per fixture was R310, R311, R311, R310, R310, R311. Browser sessions and drafts used fresh isolated contexts; other machine activity was not controlled. Times run from file selection to Ready, settled frame and enabled preview download. Draft times run from opening the saved-draft chooser until the restored status appears and include chooser/IndexedDB work. This is a small observational sample, not a CPU, memory-pressure, heap-peak, allocation, or isolated parser measurement.

| Fixture and measurement | R310 median (range), ms | R311 median (range), ms |
| --- | ---: | ---: |
| Building-Landscaping open | 984.1 (978.6–1019.9) | 984.0 (963.9–1000.4) |
| Building-Structural open | 302.7 (301.6–318.4) | 321.5 (320.3–321.6) |
| Infra-Landscaping open | 1500.2 (1421.3–1553.8) | 1558.3 (1436.0–1581.6) |
| Infra-Landscaping Name-draft reload | 4107.3 (4040.8–4385.3) | 4102.7 (4093.7–4156.3) |

Terrain timing and large-model ranges overlap. The 58.1 ms median difference on large open is not enough to establish a repeatable regression or assign causality to coordinate capture. Structural is a different visible workload: #69 is not focusable under R310 and is rendered under R311. Three observations and peer activity cannot isolate overhead. No general claim about memory or other models follows from these timings. Source: ifc-r311-pressure-benchmark.ts; exact receipt 20261230T043348925Z-90890-rrjpu5.

Fixture identities: Building-Landscaping.ifc 1,073,991 bytes SHA-256 93253acebf6c2d9bfeb1300c3c8d2fdf663ea24746e5cddb8392aaf50f9a0ca8; Building-Structural.ifc 185,139 bytes SHA-256 db64895488aad4eab082c8292f5632145b0fc864c0642d4fe667404882bacf27; Infra-Landscaping.ifc 2,348,837 bytes SHA-256 378f25564c4fc969225370e322e8ec0d16ce52239e68dd5572e4681879e33fca. Every one of the 18 browser opens exported bytes identical to its original input. The six terrain #66 Focus canvases matched pixel-for-pixel. Each large-file Name edit was saved as a local draft, restored after reload, and compared to that run’s edited download; Undo then exported the exact original input.

A separate one-pair run also compared the edited 2.35 MB native export across versions: both SHA-256 8486ce404cfd2db33e6e6787189347481308c0c8a31c5a11e1177987070dc245, and each restored draft and Undo matched its expected bytes (20261230T043552552Z-97076-6kdjnc). This single pair is a byte-invariant check, not an additional timing claim.

On R311, official straight reference-axis opt-in/section behavior, axis-only refusal, circular axes and actual restored-draft worker cancellation/recovery passed 4 tests / 51 assertions (20261230T043517751Z-95454-mzwm2s). The cancel check verifies retry-worker termination, no post-termination progress and exact original export after recovery/Undo. It does not measure large-model cancellation latency. No ordinary or registered source was edited for this audit.
