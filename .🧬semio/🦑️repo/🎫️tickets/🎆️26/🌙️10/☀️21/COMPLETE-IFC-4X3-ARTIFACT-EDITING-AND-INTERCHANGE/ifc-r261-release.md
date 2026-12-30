# IFC editor R261 release evidence

R261 is staged and byte-verified in the local Pages checkout. The eight payloads total 6,622,993 bytes with inventory `ea5ed7e7a68cc48b87ceb3017d4f97ade3c2d8d3d303df653cf6e0a566657c96`. The user retains commit and push. The runnable proof met the December 27 milestone at 04:26 Europe/Berlin.

IFC4.3 plan grids now display their authored axis tags. The renderer places readable labels near exposed endpoints, clips the candidate segment to the viewport when the authored endpoint is off-screen, and leaves room around other labels. The original grid-placement fixture showed all ten tags at desktop width. Section view suppresses the overlay. Independent WebIFC 0.0.81 found the same tags on the exact source records. [Source cases](ifc-grid-labels-cases.json)

Applying opening dimensions numerically equal to the current geometry consumes only that exact submitted draft. Both mouse Apply and Enter followed by blur now permit selection without a discard prompt. Unrelated or later drafts remain protected. Actual move and resize still retain their native identities and reversible bytes. [Opening evidence](ifc-opening-noop-release.md)

| Verification | Run |
| --- | --- |
| Exact R259 missing grid labels red | `20261229T222535184Z-50078-3b6gmn` |
| Exact Chromium grid labels, picks and grid-only PNG, 3 tests and 21 assertions | `20261229T223317084Z-44338-trk4tw` |
| Exact Chromium opening no-op, actual edit, form submit and rotation, 6 tests and 78 assertions | `20261229T223317084Z-44339-jwlkjo` |
| Independent WebIFC authored tags and Three.js screen boxes | `20261229T223114768Z-19142-p2p1a6`, `20261229T223356347Z-52522-ymndwl` |
| Strict virtual TypeScript and independent package authentication | `20261229T223300078Z-41150-sfucwt`, `20261229T223309465Z-42842-47babl` |
| Guarded install, ordinary build, strict TypeScript and independent package match | `20261229T223356218Z-52434-zsrxqp`, `20261229T223356339Z-52523-c2vq0m`, `20261229T223356345Z-52524-uatbms`, `20261229T223411397Z-55564-h49p5s` |
| Pages stage and independent checkout match | `20261229T223416924Z-56420-gi29vt`, `20261229T223417163Z-56469-e0r4p4` |

[R260 evidence](ifc-r260-release.md) · [Production gates](ifc-production-gates.md)

The full exact Chromium suite passed 239 tests and 2,463 assertions across 188 files in `20261229T223810909Z-8153-46sqe2`. Independent receipt verification completed in `20261229T224538975Z-25852-ivxa22` against suite inventory `b4bcd194cdf16be4f72c6eddce43019fb1318559406c4c57e3870188bd491736`.
