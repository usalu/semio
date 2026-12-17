# Mounted Load Case Inspector

On stable receipt `916549aa0f0f257af6c4a59851e5a895ee78e8b6be7a1c64dee92b9742e8f465`, `fem-self-weight-smoke.ts` passed for 2D and 3D. It selects the existing `dead` load case from the artifact tree, toggles the Inspector's Self Weight control, navigates away and reselects the same identity to verify persisted state, then uses the normal History Undo control and verifies the original state and identity. The receipt is rechecked after the run. No host issue was established in this path.
