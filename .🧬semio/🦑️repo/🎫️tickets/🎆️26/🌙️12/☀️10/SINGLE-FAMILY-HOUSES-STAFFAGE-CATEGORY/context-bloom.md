# Daily bloom density

## From garden stage to drawing

Each species enters the model with its existing foliage value, colour and bloom intensity. Five intensity values control whole heads in the grasses and flowers and alternate groups of foliage on tree and shrub crowns. A fixed phase for each specimen staggers adjacent plants. A rising bloom stage retains the parts already open on that plant. This leaves permanent branches and stem positions in place, and the flower heads retain their original radius. Site symbols use an sRGB interpolation between the foliage and flower colours at the fraction of model parts open. This represents aggregate coverage at architectural scale. It does not estimate individual flower numbers.

The dormant spring bulb in the Douro planting no longer produces above-ground geometry or a filled site symbol. The reference calendar samples at 15 July and 15 October now require absence of the flower layer in both outputs there. The July Garden Veranda sample retains full-size heads, and January has none. The earlier implementation failed that January case.

## Regional trees

The optional foreground woodland and orchard use the same site foliage stage as the garden. Each crown radius scales by the cube root of the foliage fraction. This gives each leaf ellipsoid the requested volume fraction while keeping its centre and branch framework fixed. The dormant stage displays the wood alone. This is a geometric proxy and overlapping ellipsoids prevent direct interpretation as measured leaf area or biomass.

The original landscape failed the quarter-volume test. The revised case uses the daily Garden Veranda profile, 26 canopy groups and all five stages. A Three.js scale-matrix determinant independently checks each positive crown volume fraction. All nine landscape cases passed with 6,844 assertions. The combined context, tree and bloom rerun passed 52 cases with 7,369 assertions including January and July print suitability. No new full 3D images were rendered for the density changes.

## Checks

The language-neutral fixture covers five intensities across three- and seven-stem groups and three-, six- and seven-part crowns. The retained ticket test checks twenty specimens in each case and compares their plan colour with an independent Three.js interpolation. It also walks the reference daily sequence until all stages are reached for each of the Garden Veranda tree, shrub, flower and grass roles. In all four cases, the number of flower-coloured 3D ellipsoids rose at every stage from zero to peak. The bloom run passed 10 cases and 2,052 assertions. The permanent house-context subject and oracle were invoked directly and matched. This check uses the default seasonal timing without a weather override.
