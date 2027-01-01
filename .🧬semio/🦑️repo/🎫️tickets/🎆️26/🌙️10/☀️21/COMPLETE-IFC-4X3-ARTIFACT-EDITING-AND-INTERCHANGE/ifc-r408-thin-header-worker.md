# Small IFC edition detection worker

R408 keeps native geometry and the earlier IFC editor behind separate message-driven imports in the same dedicated worker. Probe and STEP header detection retain the common request gate and progress. Native IFC4.3 preview still owns the original snapshot batch acknowledgements, and the earlier IFC editor continues to own its retained state and exact source export.

The raw worker bootstrap graph is 85,093 bytes in the built R408 package. The R406 graph was 5,019,227 bytes, and the R407 earlier-engine split measured 2,037,655 bytes. The R408 reduction from R406 is 98.3 percent before compression. These are asset dependency counts, with native and earlier evaluators still loaded on their respective requests. Measurement `20270101T100201938Z-99022-emqh6f`. Strict TypeScript passed in `20270101T100154855Z-98044-d7e9m5`.

The exact standalone package passed three native tests and 13 assertions. The platform worker adapter exercised successful header detection, batched native IFC4.3 meshes, and IFC4 and IFC2X3 open and exact source export. Two artifact tests confirmed both evaluation entries remain outside the header graph. Receipt `20270101T100313760Z-6348-bbjz3x`. The release also gates actual Chromium and WebKit worker messages, plus offline restore with exact edit replay.

Two ordinary builds authenticated 15 assets totaling 7,056,536 bytes. Combined plan against R406 `b0244796b8316d26af37c1652873a6d53385ef2cb3d371a8a06d489ae107a033`. Package `d302acc64cd739cde0080d7095408630071c8dfe857531424157b8cefd5833cc`. Authentication `20270101T100218174Z-1416-8pasqe`.
