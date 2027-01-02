# Draw stroke preview evidence

The pinned pattern journey now verifies the executable entry response received by the browser against the staged inventory. It samples the exterior stroke band relative to rendered CSS geometry and converts the bounds to canvas backing pixels. The sampling range is clear of the shape fill and covers the same CSS position at normal and high density. The fixture varies both viewport height and density and verifies the crop independently with Sharp.

The held preview must change, the saved stroke must reflect the released handle, and the canvas must match the held frame. Undo must visibly restore the initial stroke before redo can satisfy the final check. Redo must reproduce the held frame outside the active gesture. This avoids treating a lingering preview alone as commit evidence. The [overlay review](stroke-journey-overlay-review.md) records the source trace.

The expanded crop regression failed before implementation in run `20270101T060809328Z-74682-f0875g`. All four gradient and pattern pixel tests passed in `20270101T060832225Z-96506-zaq9ki`. The updated journey parsed in `20270101T060846929Z-11250-looct2`, and the six pinned acceptance orchestration tests passed in `20270101T060846403Z-11251-qe9jpz`. The scoped diff check passed in `20270101T060846345Z-11253-8f8t9v`.

The [borrowed stroke fixture](draw-borrowed-stroke-paint-jan01.md) now covers absent paint and stroke, solid, linear, radial, conic, pattern, indexed bounds and nullable fills. The expanded Bun case passed. The native case is still queued.

The [admission review](admission-review.md) identified the exact native memory waiter and Vite queue position. The release producers, staging, pinned acceptance, and promotion had live PIDs in `20270101T060846146Z-11252-s76kvn`. The Pages checkout still has the previous verified preview. The exact candidate browser journey has not run.
