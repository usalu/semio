# Sphere section certification

The placed solid-cut producer supplies generated sphere metadata without binding it to an immutable geometry object. Previously the drawing analytic shortcut accepted ownership and placement tags alone and could replace an independently changed mesh section with an unrelated sphere cap.

The sphere section owner now issues deeply copied, frozen descriptors and recognizes issued identity. The generated analytic path additionally requires complete section loops corroborated by the mesh before refining them. The supported exact case is a stock sphere with strictly enclosed, mutually disjoint spherical cavities. Union, crossing union, crossings, overlapping or non-enclosed cavities, tangent cuts, unregistered descriptors, and uncorroborated contours retain the real mesh section. Pairwise certification yields cooperatively. This deliberately does not certify analytic boolean sections for crossing or partially intersecting cuts; metadata alone cannot prove the source mesh under the current API.

Neutral fixture `🔵️certification.json` and the Three.js-backed `🔵️certification.test.ts` cover enclosed shell refinement and area, issued identity and deep immutability, complex metadata refusal, replacement of geometry with a box, and tangent refusal. The existing sphere cavity suite supplies additional mesh/analytic comparisons.

Focused execution: `repo test-file` run `20261230T183511741Z-39833-jjwpwp` was cancelled while waiting on prerequisite builds. Admitted direct Bun run `20261230T183830909Z-49214-0xuwpc` waited more than three minutes for 512 MB under host memory pressure and was cancelled (exit 130); tests did not execute and results are not yet established. No build or browser was started.
