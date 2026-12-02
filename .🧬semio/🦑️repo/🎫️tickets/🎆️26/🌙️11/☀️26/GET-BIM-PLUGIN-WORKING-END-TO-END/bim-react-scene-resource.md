# BIM React Scene Resource Receiver

The exact published Family House opened and displayed its title, then reported `NodeCapacity` from the 3D surface producer. No canvas appeared before the 180-second browser deadline. The scene's text carriers count toward both the producer tree and retained document record limits. [Family House capacity audit](family-house-scene-capacity-audit.md)

The renderer recognizes ordered resource markers beneath each declared lane. Marker authority binds the mounted window, surface key, lane key, and segment index. It also checks the sum of segment extents against the lane declaration before requesting data. The receiver requests one page at a time, verifies each segment with the existing window-resource reader, and assembles the lane only after its complete FNV-1a digest agrees. It clears the current request when a segment ends or its receiver unmounts. Inline lanes still use the existing resolver.

The focused Bun probe passed with the real reader and a language-neutral two-segment fixture. It rejected a foreign window, an out-of-order segment and corrupted UTF-8 bytes with the same extent. A separate React hook test mounts the real receiver with Testing Library, checks request ordering, and verifies cleanup on unmount. The Vitest command is queued for memory admission.

The owning React suite passed all 14 selected tests. The mounted hook test supplies a distinct host window identifier and authenticates resource markers against the guest identifier, while still sending requests through the original host-scoped body channel. Missing resource markers suppress partial scene paint while patches arrive.

The editor and viewer now select the paged World3d producer in response to a renderer advertisement scoped to the requested body. The React actor refresh supplies that advertisement. The native renderer still needs its own retained reader before it can advertise the capability. The strict Demo build contained the earlier retirement and Vite fixes and was captured before this transport landed. The next held build captures both the producer route and the React receiver.

The mounted receiver had a separate page-to-inline cleanup defect. When a lane with an outstanding request switched to inline with the same digest, the empty page plan was interpreted as a partially arrived patch. The old request survived until unmount. The receiver now verifies the complete inline carrier's byte length and digest and clears the old request immediately. Missing carrier text and same-length corrupted text leave the original request intact.

`verify-bim-inline-scene-release.ts` reproduced the missing page-zero operation with the live hook and Testing Library before the change, then passed with the partial, corrupted and complete variants. All 14 selected tests in the owning React suite passed, including the same update through a real retained document store. The runner skipped 222 tests outside the selected suite.
