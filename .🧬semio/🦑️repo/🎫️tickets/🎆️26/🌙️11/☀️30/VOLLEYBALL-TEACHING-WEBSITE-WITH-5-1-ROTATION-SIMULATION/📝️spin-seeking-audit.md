# Ball Spin and Seeking Audit

Before the fix, the 3D ball rotated during ordinary playback, but its surface orientation depends on the route taken to the current time. Scene3dRenderer stores a mutable spin quaternion and integrates the current sampled angular velocity only when the time delta has magnitude below 0.5 seconds. A larger seek leaves the old quaternion unchanged; smaller seeks apply the destination velocity across the entire jump. Returning to the same timestamp can therefore display different markings, and replay cannot reconstruct the correct rotation.

The rally choreographer records angular velocity in ball keys. Snapshot sampleTimeline linearly interpolates it in 🔨️modules/🎞️snapshot/🟦️.ts:70–86. The scene receives a Snapshot, not the Timeline: site simulator 🎬️stage/🟦️.tsx:66, 78 samples and passes the snapshot; 🔨️modules/🧊️scene3d/🟦️.ts:484–492 draws it. The stateful integration is at scene3d lines 139, 258–265, 307–312 and spin placement at 354–373. A deterministic solution needs historical orientation supplied or derived before drawing.

Float flight is modeled by the seeded, spin-attenuated knuckle force in 🔨️modules/🏐️ball/🟦️.ts:2–9, 195–196, 279–296. No definite missing float link was identified in this focused inspection. Paths are relative to 🎓️teaching/🏐️volleyball.

## Resolution and verification

The snapshot sampler now integrates the world-space angular velocity into a unit quaternion from the first key. Collinear spin integrates exactly, including changes in speed or sign. Changing axes use a fourth-order Magnus step with at most 0.1 radians of angular travel per subdivision. Equal-time keys preserve orientation through contact, and the final velocity continues after the final key. A weak cache keyed by the immutable ball keys stores the orientation of each visited key. Timeline copies that share the same keys reuse the cache. Independently generated timelines with an identical incoming track produce matching markings when the match branches at serve contact.

The 3D renderer reads the snapshot orientation directly. The persisted timeline and playback transport retain their existing formats. The independent Three.js projection with 8,192 midpoint steps agrees within one microradian for the changing-axis track. Tests also cover reflection, sign-changing collinear spin, contact continuity, replay, and direct seeks. The rendered panel of the actual ball asset returns to the identical instance matrix at the sampled times.

The regression test failed before implementation. The focused snapshot and scene Vitest selection passed all 57 tests across three files. The domain package TypeScript check passed. The repository test wrapper queued for machine capacity, so these checks ran with the installed workspace binaries.
