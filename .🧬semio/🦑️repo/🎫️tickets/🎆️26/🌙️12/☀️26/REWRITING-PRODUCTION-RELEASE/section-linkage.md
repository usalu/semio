# Section linkage

The drawing module statically imports analyticSectionBodies, which imported nonexistent sectionSphere and sectionCone exports. The authored modules expose sphericalCap and conicalCap, both taking the framed B-rep source and owned section body. The caller now uses those APIs.

The sphere and cone neutral fixtures compare the resulting sections with Three.js mesh-plane intersections; both suites passed (7 tests), and the cylinder integration suite passed (13 tests), including cone dispatch. The stale direct cone suite was replaced with horizontal and outside fixtures; oblique and perspective direct coverage remains desirable.
