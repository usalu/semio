# Stereographic patch

Two shared-endpoint sphere arcs project to rays from the finite endpoint when the other endpoint is the projection pole. Rows linearly interpolate the two projected samples, preserving each supplied seam exactly. Adaptive column subdivision enforces the angular budget; each generated triangle is checked for nonzero outward orientation and folds. The generator observes work and triangle budgets and yields after each row.

Focused tests cover a quarter-sphere wedge, offset small-circle arcs, both orders, preservation of Float32 boundary samples, angular bounds measured independently with Three.js, cancellation and both budgets. `repo tools exec --light bun -- test ./🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🔌️host-ports/🔪️solid-cut/🌐️sphere-cut/triple-stereographic.test.ts` passed 3 tests and 3,527 assertions.

The input arcs must use identical endpoint values and equal numbers of samples, in the same endpoint order. The caller must enforce the original sphere-cap constraints with its numerical tolerance after transforming generated points to world or mesh coordinates. Near-degenerate or non-monotone projected arcs are rejected.

When a coarse spherical triangle reverses orientation, the helper selects the stronger quadrilateral diagonal and retries with finer columns; budgets bound unsuccessful refinement. A deterministic 320-case integration sweep closed all 119 admitted cases after this change, with 201 cases outside the triple-intersection admission.
