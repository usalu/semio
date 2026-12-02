# Smooth motion at joint stops

The previous Catmull–Rom curve could travel beyond the rig's declared stop between two valid keys. The rig then clamped the overshoot, producing a stretch of stationary movement followed by a sudden velocity change. The tower crane paid out up to 35.315 m despite two keys holding the hook at its 34.5 m payout limit. The problem also appeared in hinges, thermostat knobs, sliders and constrained human joints.

Each constrained tangent now uses the nearest slope that keeps both adjoining Bézier control points inside the joint's range. The two adjoining smooth intervals take the same slope at their shared key. The rig uses longitudinal distance for an oblique prismatic joint. Unlimited spin, the authored root and scalar tracks keep their original curve.

The language-neutral fixture covers an unevenly timed hold at the lower stop, a reversal at the upper stop, and motion through an intermediate key. The native samples agree with Three.js cubic Bézier curves for the hinge, twist and 30° slider. The unlimited shaft matches its unconstrained reference curve. The test produced a limit excursion before the fix. All 24 tests across the smooth-continuity, clip-sampling and foot-plant suites passed after the change, and the staffage TypeScript project typechecked.

A same-source comparison used the current 382 authored assets with the tangent bound toggled and sampled all 1,009 clips at 137,857 times. It measured each physical channel at the keys and fifteen times within each key interval. Before the change, 270 clips exceeded declared travel at one or more samples. After the change, none did. This comparison also records actual world-space pose differences at each declared contact. Major differences in crouching, material handling and transport sequences are under separate contact review. The travel check alone does not establish a correctly planted foot or a supported load.

The independent mechanical rescan found zero excursions across 507 clips at 22,761 key, phase and intermediate samples. All 36 targeted action vectors passed at that checkpoint.

Run `joint-travel-comparison.ts` through the registered Bun runtime. It saves the comparison and its bypassed-tangent module under the ticket's generated directory.
