# Animation frame stepping

The animation transport labels its controls Previous frame and Next frame, but rounded the current time before moving a frame. From 1.01 seconds, Previous skipped the 1.0-second frame and landed at 0.9667; from 0.02 seconds, Next skipped the 0.0333-second frame and landed at 0.0667. The actual mounted buttons reproduced both failures.

The transport now chooses the adjacent frame in the requested direction and treats floating-point values very near a frame as aligned. It continues to clamp to the clip duration and pauses on a step. Invalid and zero frame counts do not alter the state. This is separate from the slider endpoint correction.

The language-neutral fixture covers off-grid and exact-frame stepping, near-grid rounding, distinct times on either side of the tolerance, and sub-frame clip endpoints, while the mounted transport checks focus remains on the invoked button. A Three.js GLTFLoader/AnimationMixer stage test independently compares the resulting posed vertices at both expected frame times. Ticket timeline.vitest.ts: 15 passed; rig stage and transport Bun suites: 20 passed, 188 assertions. No release browser or native build was run.
