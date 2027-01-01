# One-sided IFC texture preview

The R374 experiment extends the R373 viewport candidate to respect the authored positive and negative sides of direct pixel textures. The official IFC4.3.2.0 definition associates the positive side with the surface normal and the outside of a solid. The viewport orthographic projection's screen axes cross toward increasing painter depth, so the projected orientation of the geometry producer's world triangles determines the visible side. Thin or numerically ambiguous projected faces receive the ordinary surface paint. Section clipping and all three viewport painters receive the filtered texture on the original triangle. [IfcSurfaceStyle](https://standards.buildingsmart.org/IFC/RELEASE/IFC4_3/HTML/lexical/IfcSurfaceStyle.htm) · [IfcSurfaceSide](https://standards.buildingsmart.org/IFC/RELEASE/IFC4_3/HTML/lexical/IfcSurfaceSide.htm)

The native mesh publisher reverses the second and third corners of each represented triangle under a reflected transform. The texture path accepts that same uniform reversal and reorders UV corners to match. It refuses unrelated reordering and mixed winding patterns. The package still requires the source-owned IFC texture binding and retains the current authored transformation subset. This work addresses the style side of the official boiler, whose texture itself repeats on both UV axes.

- Schema-first face and corner vectors passed against Three.js in `20270101T044528598Z-98612-j0q1hb`, with 24 assertions.
- Native composition verified the official 796,767-byte IFC4.3 boiler fixture, including its 256 by 256 pixel texture and authored positive side. A negative-side mutation yielded identical texels and UVs with opposite sidedness. An invalid side was refused. Seven assertions passed in `20270101T044616907Z-5767-4j05l3`.
- Full application strict TypeScript passed `20270101T044528598Z-98613-cit1te`. Two ordinary builds matched, with ten assets and manifest `d3b78bd83291562a6e03fcd50fa8800701330a008fbf0814b882a21ddc836154` in `20270101T044538447Z-1128-yugycx`.
- Actual Chromium acceptance `20270101T044658712Z-11106-icxphi` is queued for oriented type and mapped occurrence previews, the original boiler and native export.

The candidate is ticket-local. The Pages checkout holds authenticated R372.
