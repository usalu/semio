# IFC editor R260 release evidence

R260 is staged and byte-verified in the local Pages checkout. The eight payloads total 6,621,257 bytes with inventory `c59a8468a6dbb03ccc5a48551d60b26222349bbc9743d86907114a8dd8b30528`. The user retains commit and push. The runnable proof met the December 27 milestone at 04:26 Europe/Berlin.

IFC4 privately owned no-unit Identifiers now support editing under the exact occurrence, property set and revision proof. The IFC4 limit is 255 Unicode code points. The German and English browser test edited `z-day` to `München` in the retained IFC4 house, rejected 256 characters, and exercised exact Undo, Redo and draft restoration. WebIFC 0.0.81 independently verified property #3357 and its existing ownership relations, plus all 6,051 unrelated records. [IFC4 evidence](ifc4-private-identifier-audit.md)

Applying zero, signed zero or ±360° now consumes the rotation draft without creating an edit. Invalid and unsubmitted nonzero inputs retain their draft. The native source remains exact after no-op and after undoing an actual rotation. [Rotation evidence](ifc-rotation-noop-release.md)

| Verification | Run |
| --- | --- |
| Exact Chromium retained IFC4 Identifier, IFC4 real boundary and IFC2x3 multi-member, 3 tests and 8 Bun assertions plus browser checks | `20261229T222707443Z-68857-3izitq` |
| Exact Chromium rotation no-op, actual rotation, geometry no-op and grid picking, 4 tests and 58 assertions | `20261229T222707362Z-68861-x5xgap` |
| Independent WebIFC on exact browser IFC4 export | `20261229T222757396Z-78865-71d8qn` |
| Strict virtual TypeScript and independent package authentication | `20261229T222650451Z-65385-640a6r`, `20261229T222659699Z-67447-ckj4t1` |
| Guarded install, ordinary build, strict TypeScript and independent package match | `20261229T222757135Z-78853-eqcy02`, `20261229T222757319Z-78866-r5hxlc`, `20261229T222757335Z-78864-0v0c3m`, `20261229T222818789Z-83247-ryelvi` |
| Pages stage and independent checkout match | `20261229T222824140Z-84515-a8af5j`, `20261229T222824338Z-84523-5d3p0y` |

[R259 evidence](ifc-r259-release.md) · [Production gates](ifc-production-gates.md)

The full exact Chromium suite passed 235 tests and 2,419 assertions across 185 files in `20261229T223048033Z-13814-kk84e0`. Independent receipt verification completed in `20261229T223751324Z-2949-41imax` against suite inventory `b0854a3f74276085eb48fd9fafe84348d04338dc2af85e2aeb8d173af59753b9`.
