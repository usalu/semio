# Signed GIS History Acceptance

The signed Studio verifier already selects an exact 65,536-byte Terrain raster, verifies every sample through the canonical export, and checks exact Undo and Redo before and after reload.

The shell's history display projects the last eight actions. Requiring older edit IDs to appear after reload or archive import made the verifier fail when shell actions pushed the edit out of that display. The signed verifier now asserts the single Clear Overlays commit immediately and checks feature state through Undo and Redo. After reloading Map, it exercises Undo and Redo against the saved position counts. Both archive verifiers check recovered state and Undo and Redo in the imported session. They record the displayed tail for diagnosis.

Managed Node run `20261212T234457634Z-63029-bltxb3` reproduced five failures against the old archive assertions. Run `20261212T234506651Z-63124-1brgpa` passed all 13 focused tests after the change. Fixtures model a full eight-entry tail with the edit absent and reject Undo that fails to restore the prior Map feature count or Terrain bytes. Run `20261212T234431096Z-62879-05764g` exercised the edited shell verifier checkpoints with isolated fixtures. A signed browser run remains pending.

At 23:45 UTC the signed supervisor still had 543 recorded Cargo units, with the last update at 21:48 UTC. Its repaired acceptance scripts are loaded when the launcher reaches browser verification. The local replica reported fresh and converged. The native receipt watcher remains armed and verifies freshness before calling the gateway.
