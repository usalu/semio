# Plan context-menu selection update

The proposed Canvas2dHost change derives only its framework-owned Zoom to selection row from that host’s current folded scene layers while the menu remains open. Guest rows and callbacks retain their identity. The projection is local to the host, with no global selection authority or speculative hit. The 0803 draft contains the navigation row but does not override the Canvas2dHost source modified by this proposal.

- Host preimage SHA-256: `4b76c1c94000097e61b3ac32fe52363cf793d85f9e4306f5b0c0337a984f72f5`.
- Escrowed host object SHA-256: `a1235a074a124522834987785375f5256dce87f654da4b31ae203c6b32920c6e`.
- 0803-relative fragment `bim-plan-menu-fragment-0803.json` SHA-256: `7487fe0e0c53c79492df71d78742f816e21549727a4262dfd35e98ebbbbb3373`. The proposal and generator are `bim-plan-menu-proposal.patch` and `bim-plan-menu-proposal.mjs`.
- Patch applies against the pinned source: run `20261230T080757525Z-48278-kge61s`. The focused mocked React regression passed 1 test and 14 assertions: run `20261230T080822186Z-53796-jh5yw2`. It uses the actual folded-layer parser and staged navigation function, exercises successive selected and unselected layers, independent host scope, collision with a guest row, callback identity, and immutable inputs.

The expanded fixture also mounts the actual ContextMenuController with React and JSDOM: run `20261230T081157637Z-98853-j4dliy` passed 2 tests and 19 assertions. Keyboard focus remains on the guest row through a folded-layer refresh; keyboard activation invokes its owner-bound callback, then the newly enabled framework row invokes its own callback. This is a lightweight controller fixture rather than a complete Canvas2dHost mount. No browser or native run was performed. Until updated folded layers arrive, a fast click can still observe the previous scene; the proposal does not claim to resolve that publication interval.
