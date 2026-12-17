# Scene Identity Batching Review — December 13

Read-only comparison of `wgpu-mounted-draw-scene-identity-batched-dec13.zip` with its earlier identity stage. No additional runtime test.

The merge helper returns true on every completed placement, including the final placement after pass transition; it returns false on a partial byte comparison, preserving its offset and yielding. Source array changes only in the `output == len` branch, after the last placement of that pass, then width and run cursors reset. Search performs at most 16 comparisons, breaks on partial comparison and returns Pending; Found and Missing reset its cursor. Each comparison inspects at most 64 bytes on each side, so a batch compares at most 1,024 byte pairs / reads 2,048 input bytes, with at most 16 position placements and constant boundary work. The final placement performs one pass transition. No control-flow or authored-order blocker was discovered in this diff.

Accounting remains a contract question: the enclosing cursor reports one semantic/source work unit per batched step, not sixteen per-item units or an explicit byte charge. This review establishes the fixed upper bound, not that the genuine scene Work grant definition admits this amount per reported unit or that the original ledger/retirement lifecycle has been proven.
