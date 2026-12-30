# Periodic analytic linework

Recognized cylinder, cone, torus and sphere topology marks a repeated edge on one face as a periodic seam. Drawing skips those marks while retaining tessellated silhouettes and raw analytic curves for bounds. Unknown geometry and version 1 authored wires remain unmarked. Sphere recognition relies on the shared topology validator certifying both collapsed poles and the complete canonical meridian trim.

Sphere and ring torus fitting uses exact support extrema under affine placement, including shear. Cylinder and cone already have exact extrema from their cap ellipses and apex. Curves remain part of the bound, and excluded default layers are respected.

Validation: `repo --language=en tools exec --light bun -- test ./🧰️framework/🔨️modules/🖱️ui/🎬️scene/📐️math/🧊️brep/periodic.test.ts` passed two tests and 35 assertions. Language-neutral cases cover four recognized solids. A modified torus checks unrecognized boundaries retain their edges; an authored version 1 wire remains unmarked. Independent Three.js sphere and torus meshes under a sheared affine matrix bound the exact extrema within tessellation error. The repo MCP test-file and typecheck requests remained queued during this check.
