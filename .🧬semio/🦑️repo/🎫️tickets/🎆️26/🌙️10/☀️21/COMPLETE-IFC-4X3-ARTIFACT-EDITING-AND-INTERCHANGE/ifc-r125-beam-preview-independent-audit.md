# R125 beam preview guard static audit

The candidate adds the rectangular mesh check to beam edits only when the inspected target has a section. Section eligibility requires an unshared, singly owned rectangular AREA profile with valid dimensions. A beam with a nonrectangular or shared profile has no section and retains the generic depth-only mutation branch without this new rectangle guard. Existing ordinary staged preview checks remain. No new restriction on those generic beam edits was found.

Beam duplication calls inspectExtrusionDepth, which requires the single represented IFCEXTRUDEDAREASOLID matching the item; the duplication authority additionally requires the profile entity to be IFCRECTANGLEPROFILEDEF and runs the rectangle extrusion projector before producing the diff. The staged guard then validates the copied product mesh inside the history inspection callback before publication. A shared source profile may be cloned privately if the duplication authority's other ownership rules permit it; its copied mesh still receives the guard.

No definite scoped release issue was found. This is static review only; the reported scoped gates were not rerun. The guard checks finite eight-corner nondegenerate triangles, not general mesh topology, and applies to this established rectangle projector.
