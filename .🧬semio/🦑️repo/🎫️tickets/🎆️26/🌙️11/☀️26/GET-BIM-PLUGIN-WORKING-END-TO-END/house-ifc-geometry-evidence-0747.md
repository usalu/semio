# House IFC geometry acceptance

The normal House IFC oracle now checks metre units, triangulates the authored south basement wall and the Main Stair, verifies that the parent stair aggregates two flights and a landing, and checks their world bounds within 10 mm of the neutral reference. A stair parent without a direct Body is valid in this exporter, with renderable IFC Body representations on its three authored aggregate parts. The implementation uses IfcOpenShell on those four products only. Office continues through its existing IFC schema, project, wall and slab checks.

The historical IfcOpenShell sample independently triangulated the two flights and landing into 186, 150 and 80 faces, respectively. Their bodies are IFC4 tessellated face sets. This resolves the earlier exploratory zero-vertex observation on the historical file. The result is recorded in `20261210T074516115Z-74876-fjjndo`. Geometry world extents and actual units were separately recorded in `20261210T074550894Z-90051-kwobvm`.

The old oracle accepted a missing flight body in `20261210T074642546Z-11903-as86j3`. The current normal entry passed the retained House and rejected missing flight body and missing landing controls in `20261210T074723467Z-29816-soltec`. Retained Office passed `20261210T074723477Z-29817-pc7thh`. Strict Ajv validated the House geometry fixture and rejected a missing landing declaration in `20261210T074723477Z-29818-2eyjf0`.

The positive runs read historical independently parsed files. Current browser export, the confirmed BCF/IFC identity defect and a corrected paired re-export are still open.
