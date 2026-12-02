# gbXML House Measurement Correction

The existing `fix3b-svg-uvalues.md` documents why the upper-floor bay ceiling belongs to the flat roof rather than the attic timber slab. The committed gbXML already expresses that correction; its measurement table had not been updated. The roof layers give `1 / (0.01/0.17 + 0.2/0.035 + 0.18/0.13 + 0.14) = 0.137029012594`, rounded in the XML to 0.137029013.

The independent lxml/Shapely/Numpy oracle found exactly six differences between the committed house XML and its table: the `sp-u3/c2` construction and U-value, the corresponding construction name and layer list, and layer and material counts (21 to 23). Updated only these expectations. `gbxml-measure-diff.py` reports no remaining table differences.

The standalone gbXML oracle `check` passed all four fixtures including the official 7.03 XSD, geometry, inference differential and table checks, using lxml 6.2.1, Shapely 2.2.0 and NumPy 2.5.5. No Rust build was run.
