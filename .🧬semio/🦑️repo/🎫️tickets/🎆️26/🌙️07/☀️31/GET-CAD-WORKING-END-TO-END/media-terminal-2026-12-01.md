# CAD Original Media Terminal Receipt

The staged hub `480460bd650b` rendered the valid tetrahedron OBJ with four triangles and the STEP box with twelve; undo and redo restored each exact mesh. Both also produced `shell.documentTransfer.import-failed` with `original-media.refused`, documented in `🗑️generated/all-journeys-480460bd650b/cad-journey-io.txt`.

The browser host raises that error only on the guest `Refused` receipt. The guest picker reports refusal when its mounted operation has finished without a recorded successful format receipt. The regular artifact publication lane records the matching picker’s `committed` operation. CAD imports publish their parent and new BRep atomically through the private child group, whose commit set `mounted.published_artifact` but omitted that picker receipt. Thus the group can successfully publish and subsequently be treated as refused.

The child-group commit now records the matching, source-authenticated picker operation in the same funded commit frontier. The copy budget includes the optional receipt before irreversible publication. Unmatched operations, rejected input, explicit cancellation, and source retirement follow their existing paths. The positive browser journey now explicitly checks that a successful OBJ or STEP generates no fresh refusal notice or fault after real geometry and undo/redo; the old stage fails that check.

The fix needs the in-progress fresh Wasm build and browser journey to establish a post-change runtime verdict.
