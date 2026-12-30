# Clearing a Forms number answer

A respondent could enter a number but could not remove it: the numberText control rejected an empty DOM value before dispatch, and the previous value returned on blur. The same issue prevented clearing an authored numeric default. Forms answering already treats an empty numeric text as an unanswered value.

The opt-in numberText path now dispatches the empty string as a change; ordinary numeric controls keep their existing behavior. The native WGPU path has the same opt-in handling. The shared answering vectors include empty input and expect null. A mounted renderer test verifies the empty intent and that a non-opt-in number still emits nothing.

The DOM reproduction failed before the change (20261226T171014597Z-85928-oiymz5). The targeted renderer suite passed all three cases after the fix (20261226T171122967Z-93034-3u02zt), the answering suite passed nine (20261226T171122961Z-93033-t0ta85), and the focused TypeScript check passed (20261226T171136335Z-94286-ta5h0g). The Rust WGPU and answering regressions were added but not executed because the native host remains capacity-gated.
