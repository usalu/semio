# World3dHost strict repair

Restored the optional `gumballHoldOnGrab` selection type used by the existing live gesture path: a live grab can send its initial identity stream. The pre-existing neutral grab/cumulative corpus exercises the actual gesture state machine and compares with Three and gl-matrix; no current producer of this optional selection field was found.

Restored the real hover capability context and `setHover` declaration check, with scoped primary and spawned-window providers. Direct setHover publication is gated while interaction-domain hover and local paint remain available. Existing hook tests failed 5/5 before restoration and pass 5/5 afterward.

`WorldViewFit` had an unprovided ref for an external fit control, but no actual ref consumer exists in the live tree. Its ref is optional and still installed/cleared when provided; the existing Shift+1/Shift+2 keyboard path remains active. No dummy ref or control was introduced.

Focused hover and gumball tests pass: 15 tests across 2 files. Standalone strict TypeScript for World3dHost and imports passes. This check is scoped and is not a full ShellHost compile or a browser run.
