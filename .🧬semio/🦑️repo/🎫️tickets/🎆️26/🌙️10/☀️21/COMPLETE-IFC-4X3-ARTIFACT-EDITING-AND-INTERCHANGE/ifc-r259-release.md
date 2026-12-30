# IFC editor R259 release evidence

R259 is staged and byte-verified in the local Pages checkout. The eight payloads total 6,620,955 bytes with inventory `57c7bc49ff1249c368bb2618010ab925c319037e0f72985416d6d720493a7236`. The user retains commit and push. The runnable proof met the December 27 milestone at 04:26 Europe/Berlin.

Clicking an exposed line of a visible IFC4.3 reference grid selects the authored grid entity through the normal inspector and draft guards. The closest line within six CSS pixels wins. An equal-distance hit between distinct grids leaves the selection unchanged. Body face selection takes priority. Grid hits use the exact painted frame, and the selected grid is drawn with thicker lines. Toggling the grid off disables its hit targets. Native file bytes remain unchanged.

IFC4.3 property forms keep keyboard focus after editing a typed value or assigning a type to an unset value. The editor checks the exact source successor, selection and property row before restoring it, and respects deliberate focus movement. [Property edit evidence](ifc-property-edit-focus-release.md)

| Verification | Run |
| --- | --- |
| Exact R258 grid canvas selection red | `20261229T221857630Z-60587-hp17d5` |
| Neutral pointer hit cases independently matched by Three.js, 6 tests | `20261229T222231324Z-12602-76coew` |
| Exact Chromium grid pick, grid-only, axes and camera, 6 tests and 64 assertions | `20261229T222110002Z-95515-41flmo` |
| Exact Chromium keyboard property editing, creation, unset and native scalar, 8 tests and 78 assertions | `20261229T222109958Z-95516-ivvp7w` |
| Strict virtual TypeScript and independent package authentication | `20261229T222031465Z-85869-xgrunh`, `20261229T222101363Z-93184-wmijlz` |
| Guarded install, ordinary build, strict TypeScript and independent package match | `20261229T222231172Z-12499-6547v6`, `20261229T222231310Z-12601-h3uaqm`, `20261229T222231306Z-12600-sloswa`, `20261229T222239123Z-14202-6hwb5v` |
| Pages stage and independent checkout match | `20261229T222244336Z-15381-vbq8ju`, `20261229T222244461Z-15502-b1z3ku` |

[R258 evidence](ifc-r258-release.md) · [Production gates](ifc-production-gates.md)

The full exact Chromium suite passed 233 tests and 2,387 assertions across 183 files in `20261229T222346118Z-27731-4vjgpn`. Independent receipt verification completed in `20261229T223035649Z-11094-oi2hg0` against suite inventory `5842a74d57e9fc9c6f1cb18e69d01b175d444ce076650432477c434f3bf7d7f4`.
