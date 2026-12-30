# Animated glTF points and lines

The viewport now applies glTF morph weights to authored `POINTS` and line primitives. The renderer marks authored stroke geometry to keep it visible while the rig hides generated outlines. Framing includes the posed bounds of both primitives.

Picking uses the posed vertices for stationary and smaller animated primitives. A ray first checks the posed bounds. For a moving primitive above 4,096 vertices, picking uses those bounds until the pose holds, so pointer movement avoids rebuilding the entire posed position array every frame. Releasing the stage restores the original geometry and weights.

The language-neutral fixture seeks to 1.5 seconds and independently checks the resulting 0.75 weight and vertex positions against Three.js AnimationMixer. The regression initially failed because the line was hidden. The repeatable moving-pose check covers 4,100 points, including a ray that hits the moving bounds but misses the held geometry. The rig, bounds, raycast, and stroke material suites passed 38 tests. A separate Vitest run passed two cases for core and extension materials after updating a stale assertion that expected a physical shader for core-only properties. The test now checks the lower-cost standard shader and checks the clearcoat and IOR values on a physical material when required.

Chromium WebGL rendered the production geometry and rig modules using the Three.js host port. At the animated pose, the red line shifted from columns 13–37 to 70–95 and the green points shifted from columns 9–41 to 67–98. Releasing the pose returned the original pixel ranges with zero WebGL errors. The test runs directly in Chromium. The packaged Pages release has separate verification.

Authored stroke skinning and preserving more than four skin influences across the editor remain open. The skinning audit recorded a five-influence example that moves one unit in glTF and zero in the current renderer pipeline. See [bounded source review](source-bounded-review.md).
