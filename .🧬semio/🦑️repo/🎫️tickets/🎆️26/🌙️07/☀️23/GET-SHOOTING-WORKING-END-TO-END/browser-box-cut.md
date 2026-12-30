# Box B-rep cutters in Shooting

The browser accepts v2 origin-anchored integer-grid boxes recognized by the shared topology schema and browser box certificate. The cutter path independently checks that the visible, undeformed GLB triangles agree with the certified box in the attachment frame. On each face, triangles must have outward winding, every interior edge must have one opposite partner, and the perimeter spans must cover the rectangle once. This permits matching subdivisions and refuses missing, repeated, reversed or displaced triangles. The local proof stays independent of source placement. The placed mesh keeps the established Boolean material, texture and opacity provenance. When a subject is replaced, preview and export use the resulting mesh for linework and fit.

Both subjects and cutters can be certified boxes. The browser's existing bounded polygon Boolean computes the difference. Its output is a render mesh. This release adds neither an exchange-grade B-rep Boolean result nor cutting through arbitrary analytic surfaces. For known cylinders, the overlap check uses a conservative analytic envelope in addition to the fallback mesh, so an inscribed mesh cannot suppress an analytic overlap. Unknown analytic bounds conservatively preserve the topology guard when a cutter may interact.

## Verification

- The combined geometry, host and browser suites passed **202 tests and 17,403 assertions** in `20261230T062530865Z-36889-ebighb`. The targeted Chromium test verified mesh-on-box and box-on-box through-cuts with independent Sharp samples in vector output, shaded PNG export, and preview. It also checked the inconsistent mesh refusal, curved overlap refusal beyond the faceted silhouette, and successful rendering of a separated cylinder.
- The independent Three.js tests cover the box certificate's line and pcurve endpoints, planar tessellation area and volume, and the volume remaining after subtraction from a reflected source. The targeted tests first reproduced the prior blanket B-rep rejection and the unsafe separation using fallback mesh bounds.
- Runtime import resolution covered 111 pinned sources and both release orchestration laws passed. The packaged B-rep browser gate now authors an overlapping analytic box cutter after importing and reopening the GLB and checks preview/export. Its script bundles. Its packaged run requires a fresh Shooting core.

## Release

The fresh core producer and renderer-only stage were both confirmed live. No new candidate receipt exists. The physical Pages checkout still has previous verified receipt `a463829170d3f5abfbf79b988a19f95ba59782db5b606796949e0a9d6114a673`. Native Rust compilation, full section loop integration and general B-rep Boolean delivery remain open.
