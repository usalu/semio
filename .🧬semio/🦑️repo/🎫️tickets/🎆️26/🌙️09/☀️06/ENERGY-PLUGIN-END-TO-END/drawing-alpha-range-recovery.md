# Drawing texture alpha range recovery

The drawing texture owner imported a missing alpha-range module. The bounded advertised journal search found no matching preimage in 20270101T084736725Z-50203-zayrdm. The missing import also prevented the renderer wire-drop test from collecting in 20270101T084658429Z-46757-3w8tsw.

The implemented reader builds minimum and maximum tiles from the existing pixel owner, yields every 32 tiles, and carries exact extrema up a rectangular pyramid. Queries use exact inclusive texel bounds for uniform or covered tiles and inspect only boundary tiles as needed. This provides the existing caller’s alpha bound API without asserting exact alpha-mask geometry or repairing texture upload. The pixel owner supplied by the existing caller is stable during indexing and use.

The independent SQLite rectangle oracle reproduced the missing module in 20270101T084816049Z-53859-0omoum, then passed all 25 assertions in 20270101T084849070Z-56895-4amz1c. It covers odd and thin extents, tile and level boundaries, validation failures and scheduled construction yields. The real React host import loaded 1,206 exports in 20270101T084849068Z-56893-hchz91. The complete renderer entry remains blocked at the separately claimed World3dHost pick gate in 20270101T084849054Z-56894-4m6eje.

An isolated Bun timing sample in 20270101T092325760Z-21134-37jg47 built the 2,048-square texture index in 7.23 ms total across 2,730 construction checkpoints and ran 1,000 short range queries in 6.70 ms. This measures the new range reader only. It excludes browser image readback, packing, drawing and presentation.
