# Real Scene Slot Source Isolation

The ticket-local `check-canvas-real-slot-dec13.py` links the original retained-tree crates and the candidate archive’s exact `SceneSlot`, `SlotContent`, and `scene_slot_for_node` source, using a small namespace facade only for the existing crate exports. `check-canvas-real-slot-dec13.rs` creates two independently admitted real `UiTree` instances, accepts their layouts, and obtains their real image scene slots. The test checks equal node IDs and mutation stamps, distinct tree incarnations and borrowed payloads, and that mutation of one tree changes its slot stamp without changing the other tree’s source or payload.

The bounded macOS run `repo capacity run --memory=768 -- repo tools exec --light python3 -- <ticket>/check-canvas-real-slot-dec13.py` passed one test. It uses cached crate artifacts and compiles six original crates without a whole Cargo build.

This is a partial source-identity check: the trees are test-created and named for their roles; no actual engine presentation acceptance, held frame, mounted canvas producer, or live rendering is exercised. The slot payload is an image, not a canvas. It does not establish that the real producer consumes the presented rather than candidate slot. The existing mounted producer fixture uses substitute slot/frame types; joining it with the original tree and engine remains open.
