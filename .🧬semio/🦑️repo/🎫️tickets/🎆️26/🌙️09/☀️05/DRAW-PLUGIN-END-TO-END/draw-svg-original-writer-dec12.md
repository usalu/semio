# Draw SVG writer with the production PNG codec

The [12-path stage](🗑️generated/draw-svg-funded-png-writer-dec12.zip) combines the resumable raster codec with the SVG writer's Work and retained-receipt fix. A PNG child turn that performs no work, moves no retained state and records no allocation leaves the SVG work counter untouched. A ready URI also waits for its funded transfer. Successful child work and its retained receipts continue through the original caller.

Stage SHA-256 `a214282e4cd27df2eb87b561a13ea3ed4b539fca14a135ee738c2e5f6083be7b`. The [base capture](🗑️generated/svg-funded-writer-coordinator-bases.zip) checked all 12 bases against the coordinator snapshot and 31,686 later journal events. All match the coordinator. Five differ locally. The writer itself had the same original base on both sides.

## Native original-job evidence

The [writer facade](test-draw-svg-facade-dec12.py) linked the exact staged Rust writer with the real storage bridge, original job caller, effect folding, production PNG codec and controlled retirement. Its input was a prepared image-scene fixture supplied by a small type facade. The current native replay rebuilt 92 affected units. The RAM build volume was detached after verification.

The original writer advanced its SVG Work from 25 to 26 during a nested PNG turn with zero work and an unchanged retained receipt. The staged writer left both unchanged and resumed on the next funded turn. A separate probe reached a ready URI and verified that its transfer deferred under an exhausted work effect. Both probes completed paid retirement.

| Fixture | Caller and Work per turn | Turns | SVG Work | Output |
| --- | --- | ---: | ---: | ---: |
| 384 × 384 | Original, 512 | 5,011 | 2,565,245 | 788,357 bytes |
| 384 × 384 | Standalone, 4,096 | 627 | 2,565,245 | 788,357 bytes |
| 19 × 17 | Original, 1 | 5,967 | 5,966 | 2,191 bytes |
| 19 × 17 | Standalone, 1,024 | 6 | 5,966 | 2,191 bytes |

Each pair emitted byte-identical SVG. All native witnesses passed and returned the original raster lease to a single owner before its final retirement. The [evidence archive](🗑️generated/draw-svg-facade-proof-dec12.zip) contains the medium SVG, native output, and exact stage verdict. The medium SVG SHA-256 is `76ed6bce8798dc4eceb76105d95b8e9627df0834c9ad2123ec41796c91b78bd2`.

## Independent output checks

The managed saxes and sharp witness validated the XLink PNG data URI, independently decoded the embedded PNG, and rendered the SVG. Both results matched every fixture pixel. Managed run `20261212T175910087Z-52442-85ba3n`.

The [Chromium witness](check-draw-exported-svg-chromium-dec12.mjs) opened the exported file as SVG and matched all 147,456 rendered pixels with no page fault. Managed run `20261212T180014700Z-53239-51a636`, Chromium 156.0.8078.4.

The staged SVG and executed original job used a prepared scene. Snapshot acquisition, mounted export dispatch, a fresh signed browser component, and the complete Draw editor journey remain open. Both previous editor endpoints refused connections, and the managed Rust volume still has zero free bytes. The local checkout remains retired and the production changes are staged on coordinator bases.

The [separate selector proof](draw-credited-routes-dec12.md) verified a compact route lookup and both Boolean operand reads against the real Draw model. ScopeCompiler still uses its older traversal and awaits that integration.
