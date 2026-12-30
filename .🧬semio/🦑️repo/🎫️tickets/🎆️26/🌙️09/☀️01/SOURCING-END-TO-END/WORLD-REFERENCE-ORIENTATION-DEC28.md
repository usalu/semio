# World reference photo orientation — December 28

Sourcing photo_references writes scene_photo_placement.rotation into the scene reference as rotation. Scene media rotation unpacks the quaternion as x, y, z, w; WorldReferenceProps.orientation and applyWorldReferencePose use the same order. World3dHost now forwards that tuple into orientation, and WorldReferenceRecord derives its optional rotation type directly from WorldReferenceProps. Omitted rotation retains the adapter identity fallback.

The neutral fixture drives the actual WorldReferenceLayer mapping and actual adapter pose function with Three.js Group and Vector3 as the independent rotation oracle. A 45-degree inclined plane failed before the change and passed afterward; the omitted-rotation identity case passed both times. Light Node test passed 2/2. This was not a browser or native build, and the fixture uses a unit quaternion.
