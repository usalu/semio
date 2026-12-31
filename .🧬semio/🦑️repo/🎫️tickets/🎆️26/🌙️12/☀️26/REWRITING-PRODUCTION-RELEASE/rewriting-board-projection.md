# Rewriting board projection

Viewer now mounts Board2d scenes through rule_canvas::board_scene. Shared handle IDs use r<byte-length>:<node><port>, with empty port reserved for the synthetic endpoint; board_handle_id and board_handle_parts expose the reversible mapping. A neutral directed-cycle fixture and Rust tests cover IDs and positions, but the focused cargo check remains queued and tests have not run.

Role labels are retained in node text; edge role labels and visual mark tones are not yet represented by the Board2d contract. Renderer interpretation of endpoint IDs and visual output remains unverified. Do not treat this projection as complete until those gaps are resolved and tests pass.

The board projection now maps role tones to node and edge catalogs, labels roles, and uses directed or undirected edge kinds. Read-only nodes, handles and edges are locked. The board schema strict decoder is exercised by the Rust cycle test, which remains queued. Empty compatibility admits input/output handles, but the shared host currently forbids self-links and reusing a handle; synthetic input and output are distinct to permit ordinary portless rings. Actual BoardHost gesture convergence remains unverified.

Updated: strict decoder excludes top-level wires; actual BoardSnapshot decode and portless-ring regression are authored but have not run. The Cargo test timed out waiting for capacity. Board engine rejects same-node links, occupied handles and duplicate ordered pairs; it admits empty compatibility for unconstrained input/output handles. Distinct reserved input/output endpoints support a portless ring in principle, not yet proven by BoardHost execution.
