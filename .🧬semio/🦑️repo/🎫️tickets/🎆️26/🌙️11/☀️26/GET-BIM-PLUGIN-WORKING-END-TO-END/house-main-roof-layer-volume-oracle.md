# Main Roof layer volume oracle

IfcOpenShell 0.8.4.post1 independently opened both retained IFC4 exports, generated their actual product meshes using ifcopenshell.geom.create_shape, and measured their volumes with ifcopenshell.util.shape.get_volume. Both exports gave the same rows and numerical results. The actual body of each layer is one IfcTriangulatedFaceSet; the geometry engine yields 12 vertices and 20 triangles for each. Run: 20261213T085351011Z-69166-bze06f.

Main Roof is IfcRoof #1979, tag rf-main, GlobalId 0loWS_p9oDI3HeYfdk9Q7M. IfcRelAggregates #4125 attaches the five layers in order. Roof quantity #4804 is projected area 99; #4805 and #4806 are its set and relationship. The slab quantities follow immediately.

| Layer | Product / GlobalId | Volume row / set / relation | Stored GrossVolume | IfcOpenShell mesh volume |
|---|---|---|---:|---:|
| 0 | #1985 / 2qGhK9cPpGjPk$E4ZGQZC_ | #4807 / #4808 / #4809 | 3.959999989 | 3.9599999884800234 |
| 1 | #1991 / 262ZtIbzxuk_w2b9Q5PSEt | #4810 / #4811 / #4812 | 4.949999986 | 4.949999985600031 |
| 2 | #1997 / 2R34dvCIzrvGerY1f3c5nf | #4813 / #4814 / #4815 | 0.197999999 | 0.19799999942400098 |
| 3 | #2003 / 0t5Bbc_91XUOpO5RXbYEm5 | #4816 / #4817 / #4818 | 23.759999932 | 23.759999930879964 |
| 4 | #2009 / 3lxYs6RR$zRNg8TP07Uv2v | #4819 / #4820 / #4821 | 1.583999995 | 1.583999995392022 |

These values approximately equal projected area 99 times nominal vertical thicknesses 0.04, 0.05, 0.002, 0.24, 0.016 respectively; the actual triangulated values and serialized precision produce the small residuals. The geometry measurement is independent of the quantity values but evaluates the retained capture, not a current staged writer execution.

Captures: 🗑️generated/house-content-preview/ifc-flight-without-body.ifc and 🗑️generated/acceptance-1796803866284-2d4b3063/Family-House.ifc.

Static review of the bay-roof-layer-volumes-and-main-roof-area delta found no additional definite API mismatch or one-item stall beyond the separately fixed duplicate imports. The flat layer scalar view charges one work unit and no retained item; product identity charges four work units. Triangle production adds five units to the existing 32-unit calculation and records its result in the same retained update. The authored order matches bay #4795–4803 followed by main roof #4804–4806 in the retained exports. This review does not prove all transitive turn costs or establish compilation or execution.
