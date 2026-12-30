# Staffage movement

Placements carry ordered absolute X/Z waypoints. The timeline traverses them at constant distance rate across the placement's window and faces each segment, with the placement yaw as an offset. Plan handles support pointer and keyboard editing; the selected-asset panel supports numeric editing, reordering and removal. Storage and share links retain routes. 2D and 3D playback sample the same path; SVG export integration is owned by the coordinating ticket.

The actor's individual pause holds its clip, while the shared timeline pause also holds path travel; the panel explains this distinction. Side elevation can flip direction; the front elevation remains an authored front view. Route turns are instantaneous at corners.

The movement, timeline and drag Vitest suites passed 28 cases; a further keyboard waypoint integration case passed. The movement cases compare distance sampling with Three.js, test 3D track sampling, endpoint behavior, and storage and link round trips. Repo test-file selected zero cases for the new test file and repo typecheck timed out; native TypeScript reported duplicate React types in shared UI, with no Staffage diagnostics. Blocker g1-m03-418 records the tooling issue.
