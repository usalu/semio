# 3D placement guard

The frozen staged gesture origin identifies copies that were unplaced when the drag began. Streaming continues to use the ordinary move leaf for the held solver overlay; on commit, staged rows become conditional change-placement leaves expecting absence. The conditional inverse expects the authored placement, so undo cannot remove a peer edit. Ordinary move and rotate rows remain move leaves. Solver-preview pin operations compare against the committed row captured when the pin is authored.

The language-neutral fixture includes successful placement and a conflicting placement. Its independent Python oracle and vector oracle each passed 19 cases, and AJV accepted all 19 cases. Rust regression tests cover a peer placement after the frozen origin and a changed placement before undo. The shared native build was not run because of the capacity gate. A resize-container fixture and vector also close the existing mutation-kind coverage gap.
