# IFC editor R254 release evidence

R254 is staged and byte-verified in the local Pages checkout. The eight payloads total 6,612,274 bytes with inventory `7ef75860f49d4d1cad1834525754cc6b94d6db4bad4e39b01d252595b2dd8627`. The user retains commit and push. The runnable proof met the December 27 milestone at 04:26 Europe/Berlin.

The existing reference-axis overlay displays authored straight grid footprint lines in supported IFC4.3 models with body geometry. The grid must use one FootPrint/GeometricCurveSet with exactly the curves declared by exclusive U and V grid axes, two planar endpoints per line, a declared project context and a supported 3D placement. Current support covers a planar grid with W axes unset. Ambiguous source membership and mismatched coordinate dimensions refuse the overlay. Section and type views retain their existing restrictions. Body tessellation and diagnostics remain independent of the grid overlay.

The original grid-placement IFC produced ten strokes in Top view and no strokes while a section was active. Its native download matched the original source bytes in both browsers. Independent WebIFC 0.0.81 and Three.js verified grid #283, all ten curve identities, the placement offset of −17 m east and 16 m north, and every endpoint in world metres. [Language-independent geometry cases](ifc-grid-axes-cases.json)

| Verification | Run |
| --- | --- |
| Red on exact R253 browser and missing geometry before the fix | `20261229T214736417Z-27128-3l8je8`, `20261229T214857922Z-31848-kx6unl` |
| Neutral grid, refusals, cancellation, circular and straight geometry, 11 tests and 101 assertions | `20261229T215329946Z-54948-tgbtcv` |
| Independent WebIFC and Three.js coordinates | `20261229T215416941Z-61509-3c2o4s` |
| Exact Chromium grid, axis and isolated section journeys, 6 tests and 74 assertions | `20261229T215416958Z-61510-922lam` |
| Exact stock Firefox 162.0.1 and byte-exact native IFC | `20261229T215416959Z-61512-pw0s4f` |
| Strict virtual TypeScript, two authenticated builds, guarded install | `20261229T215329886Z-54946-kdn6ct`, `20261229T215346109Z-56944-m6pmoz`, `20261229T215431358Z-63673-v3d533` |
| Ordinary build, strict TypeScript and independent package match | `20261229T215431466Z-63721-79vqbf`, `20261229T215431459Z-63720-ugvg14`, `20261229T215438901Z-64736-ucg8fz` |
| Pages stage and independent checkout match | `20261229T215456610Z-67310-dx27d2`, `20261229T215456737Z-67323-t7627g` |

[R253 evidence](ifc-r253-release.md) · [Production gates](ifc-production-gates.md)

The full exact Chromium suite passed 214 tests and 2,280 assertions across 169 files in `20261229T215525359Z-71857-7vb0c8`. Independent receipt verification completed in `20261229T220041715Z-94474-ehs4kv` against suite inventory `1e80601e38d716690724e3f8ae0305b3bf217556f8862c9d3af8ab06f044ad68`.
