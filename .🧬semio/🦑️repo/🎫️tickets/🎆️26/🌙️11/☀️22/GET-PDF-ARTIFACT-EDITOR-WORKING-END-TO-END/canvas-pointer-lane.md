# Canvas Pointer Lane

Restored the live pointer lane exports for animation-frame coalescing and bounded local drag paths. Local gestures suppress the press dispatch and include the path in the release dispatch.

The local-drag suite initially failed to import `createFrameCoalescer`. With the lane contract restored, the ticket-scoped Vitest configuration ran all nine existing tests successfully. `repo test-file` was canceled during its source snapshot, and the scoped typecheck was canceled while pending.
