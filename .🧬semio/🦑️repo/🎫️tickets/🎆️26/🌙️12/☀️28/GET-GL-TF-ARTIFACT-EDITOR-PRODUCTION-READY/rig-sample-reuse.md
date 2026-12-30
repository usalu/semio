# Reuse of decoded animation and skin samples

The viewport now reuses the validated float arrays for unchanged animation times, keyframe values and inverse bind matrices. It still reads the latest node transforms and clip metadata. Samples are keyed by the exact encoded payload within the viewport and current file. A file replacement creates a new reader, and a missing or invalid rig retires the previous map. Each reader retains entries only from the most recent valid lane, with a limit of 2,048 entries and 8 MiB of encoded key characters.

The mounted regression first failed because every array changed identity after a node edit. The passing cases verify unchanged arrays, replacement of only the edited samples, file-owner and viewport isolation, malformed-lane retirement, retirement of absent samples, and the entry limit. The mounted timeline and viewport run passed 30 tests. Transport, pose and stage now all import and passed 44 tests. These include the independent Three.js pose comparisons. Four changed TypeScript modules passed parsing.

The repeatable Bun parser benchmark reads a 1,398,272-byte rig with 65,536 keys through 24 node edits. Across three alternating trials the direct reader took 69.82 to 100.08 ms, and the viewport reader took 11.64 to 18.51 ms. The assertions compare the resulting changed node transform and unchanged final key time on every edit. These timings cover rig parsing and sample decoding in Bun. Packed browser frame timing remains pending.

The shared drawing dispatcher is present again. Its contour comparison now yields and checks cancellation inside the exact scan. The drawing verification passed 14 cases covering cylinder and cone sections. The affected rig stage run also passed. See [drawing repair](drawing-cylinder-repair.md).
