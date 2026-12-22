# WGPU brush mesh capability

The WGPU frame transaction asked every world surface to announce resident meshes, and its pending-work predicate also treated every such mesh as an outstanding brush upload. Shooting's scene has no `registerBrushMesh` action, so this generated an undeclared-action fault and delayed real edits. React's existing `puzzle3dAnnounceableBrushMeshUrls` uses the presence of the guest's numeric `interactionJson.meshResidency` as the opt-in; zero is a valid initial residency.

The shared world owner now retains that capability per surface, gates both paging and pending work, and clears an interrupted page run and local announcements if capability or the world itself disappears. A later opt-in starts a new page run. Ordinary mesh display is unchanged.

A language-neutral fixture covers absent, null, invalid, zero and positive residency. The focused Bun test exercised React's existing selector with all six cases and passed six assertions. The native world law exercises the same fixture against real announcement and pending-work owners, including capability removal during a page run and re-entry; it is authored but has not yet been run in the full managed Rust suite. A WGPU Rust/Wasm rebuild and browser verification remain necessary.
