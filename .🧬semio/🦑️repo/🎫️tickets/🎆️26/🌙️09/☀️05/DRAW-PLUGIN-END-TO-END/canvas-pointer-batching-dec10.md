# Canvas2d Pointer Batching Regression

The strict TypeScript check found an undeclared newest-only option on the Canvas2d pointer caller. Its existing stall test had also failed because the shared gesture lane retained 300 samples instead of the newest 256. The remaining nine Canvas2d pointer tests passed before the change.

The shared lane now supports this caller’s explicit newest-only policy. It keeps a fixed-capacity pending sample ring, dispatches samples in chronological order, and preserves release, cancellation, and other discrete commands. All callers without the option continue to preserve every sample in bounded messages.

The actual renderer suite passed all ten tests after the change. The neutral fixture and independent SQLite ordering checks passed three cases, including several ring wraps and four lossless batches. The strict renderer overlay subsequently reported zero TypeScript diagnostics.

[Neutral fixture](gesture-batch-retention.json) [Independent regression](gesture-batch-retention.test.ts)
