# Main gable roof layer volume source

IfcOpenShell independently read both historical captures. Gross-volume relations #4809, #4812, #4815, #4818 and #4821 refer respectively to products #1985, #1991, #1997, #2003 and #2009. The corresponding values are 3.959999989, 4.949999986, 0.197999999, 23.759999932 and 1.583999995.

The paid gable shell enumerator constructs 20 ordered shell candidates from the source-authenticated slope faces. Its raw points are shell-relative. Warm geometry applies `Affine3::translation([0, 0, placement[0]]).apply_point` before storing the solid; IFC output subsequently subtracts the storey elevation. The quantity calculation sums signed tetrahedral contributions in source triangle order using the world-space solid. The donor therefore applies the warm affine transform and folds each original nondegenerate contribution into the existing paid candidate turn, before the IFC-local shift.

The scoped volume proof binds the roof and layer to the same snapshot lease, revision, operation and parent. The IFC writer must separately authenticate the corresponding issued layer product. This draft covers the existing rectangular two-face gable shell route and does not prove merged layer groups. The proof and adapter passed rustfmt parsing; Rust compilation, full one-item fixture execution and bitwise output replay remain outstanding.
