# CAD Export Surface Witness

The managed OBJ/STL export check previously compared triangle count and bounds only. Two distinct one-triangle surfaces can share those values; the focused fixture reproduced that false pass. The existing Three.js mesh observer now sums triangle surface area and compares it with a relative tolerance of `1e-5`, in addition to its existing count and bounds checks. This is a stronger necessary condition, not identity: equal area, count and bounds do not prove equal surfaces or bind either download to the rendered scene.

The old comparator failed the new refusal assertion, then the fixture passed 11 checks after the change. Two schema-backed distinct surfaces were independently checked with SQLite cross-product area and Ajv, and a real OBJ versus binary STL fixture with f32 rounding and alternate diagonals on a coplanar quad passed the tolerance check. The focused Bun suite passed 2 tests and 8 assertions. No browser or heavyweight build ran.

No actual page reload persistence test was found in the inspected canonical journey; the archive-cancellation journey does compare the prior and subsequent exported bytes and exact instance after acknowledged guest cancellation.
