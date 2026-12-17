# Inline WGPU Group Packet Candidate

Private archive: `🗑️generated/wgpu-group-blend-packet-inline-dec13.zip`. Reproduce with `stage-wgpu-group-blend-packet-inline-dec13.py`; inspect `wgpu-group-blend-packet-inline-dec13.DRAFT.patch`. The original candidate is unchanged.

The draw list stores one inline active group and its local monotonically increasing generation. Each mark carries its previous active group and generation; crossing, reuse and close admission failure are rejected. The generation remains after clear and after candidate transfer. Marks are scoped to their originating draw list; clones retain the same local generation and must not exchange marks. Explicit groups support 255 levels; legacy opacity-only groups retain their original four-level cap and full-opacity no-op. No heap-backed nesting stack is introduced.

`GroupCompositeSpace::CanvasSrgb` identifies explicit groups, including Normal; `LinearAttachment` preserves the old opacity path. The renderer must use backdrop blending for CanvasSrgb or refuse the packet. Candidate append rejects an unclosed group and rebases local group depths under an active parent.

The focused mock Rust harness `test-wgpu-group-packet-inline-dec13.py` passed four tests under a 768 MB repo capacity grant: crossed/reused marks, refusal on open/close, legacy limits and 255 explicit levels. The source-stage unit suite includes a candidate rejection case, but the full crate could not be built because of the Rust image floor. The harness does not verify candidate append, GPU encoding, clipping, cancellation, multi-device scope semantics or third-party rendering parity. The scene still requires atomic candidate publication and error propagation.
