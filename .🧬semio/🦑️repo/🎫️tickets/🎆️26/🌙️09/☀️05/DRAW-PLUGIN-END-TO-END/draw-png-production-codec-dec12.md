# Draw production PNG codec and raster-bridge verification

The [eight-path stage](🗑️generated/draw-png-batched-encoder-coordinator-dec12.zip) retains the coordinator's PNG URI and raster-bridge interfaces. Its raster encoder now batches existing paid byte transitions within the caller's Work, item, copy, capacity and release limits. It yields after an allocation attempt and preserves the accumulated retained receipt on an error. The archive SHA-256 is `625ac2970ad3d3c9545a53930f4f211cda8401a20396e85a345650885b760564`.

## Actual production-code results

| Test | Before raster batching | After raster batching |
| --- | ---: | ---: |
| 79 × 43 raster bridge turns at 1,024 Work and items per turn | 13,767 | 150 |
| Raster bridge cumulative Work | 133,353 | 133,353 |
| Raster bridge PNG bytes | 13,714 | 13,714 |
| Actual URI turns for 8,193 bytes at one Work and item per turn | 19,172 | 19,172 |
| Actual URI turns for 8,193 bytes at 1,024 Work and items per turn | 26 | 26 |

The raster bridge produced byte-identical PNGs, SHA-256 `4d5c97cc3c6774e78fc1d0238558de02189d23d47fca1c86b25fd0eb478505c3`. The independent Rust `png` decoder matched every input RGBA sample. The 8,193-byte URI matched the independent Python Base64 bytes under both grants and retired through the real production `PagedBytes` and derived ownership implementation. The actual codec closed cancellation cuts at turns 0, 1, 25, 100, 1,000, 5,000 and 12,000. The original effect driver checked observed allocations against each physical receipt and verified that the allocator hook was active.

The [native evidence archive](🗑️generated/draw-png-production-proof-dec12.zip) records the exact runs and one emitted PNG. The [compile replay](replay-draw-png-coherent-dec12.py) resolves the cached direct dependency fingerprints and rebuilt 51 affected units in a thin local overlay. It compiled the real value, controlled retirement, byte storage, PNG encoder and raster bridge in one type graph. The [coordinator source capture](🗑️generated/png-production-closure-bases.zip) verifies affected pixel source bodies against 31,513 journal events. The coordinator PNG work, bridge, retirement and decoder files used the captured sources where they differed. Other framework source paths used this replica's current files. Dep-info confirmed the staged cursor modules and URI were loaded from the overlay.

## Open end-to-end verification

The real raster bridge remains unable to advance its PNG encoder on repeated one-unit loans. It reserved backing in two turns, then made no progress for 23 turns. The first header byte advanced with four Work. This is separate from URI emission, which completed under one-unit grants. The resulting code is staged against the coordinator bases on a retired replica.

The full pixels facade compiled metadata, then ran out of disk while archiving its native library. The isolated production codec linked and ran before that resource limit. The current fleet sample had zero ready workers, and the managed scheduler returned 401. The mounted SVG writer and fresh browser artifact remain unverified.
