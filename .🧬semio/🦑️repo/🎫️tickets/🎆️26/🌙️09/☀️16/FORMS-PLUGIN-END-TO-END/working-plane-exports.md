# Working-plane picking exports

The React Forms entry graph reaches `World3dHost/🎯️marquee-and-bridges`, which imported `SECTION_CUT_TOLERANCE`, `instancePlacer`, and `raycastSurfaceHit`, and re-exported `rayTriangleDistance` from the working-plane surface owner. None existed in that module (entry linkage receipt 20261226T221628413Z-34124-0982vl). The focused test failed on the missing named export (20261226T221855258Z-43801-vm76f5).

The working-plane owner now factors its existing raycast into a shared transformed triangle hit that returns the nearest instance ID and position; the existing `raycastSurfaces` point API delegates to it. The same transform is used by the instance-placement export, the triangle-distance export uses the shared intersection, and the 1e-6 section tolerance is shared. The language-neutral fixture covers closest ID, clipping, transforms, reflected scale, misses, disabled and provisional objects. The final eight Bun cases compare the points and IDs to Three's independent Raycaster and pass (20261226T222137309Z-63602-mvozxb).

Strict graph typechecking reported no diagnostics in the owned surface source or fixture after fixture typing, but still fails with six unrelated PluginRuntime diagnostics (20261226T222100050Z-36044-7lhvbt). The current whole-entry linkage and served application were not rerun here.
