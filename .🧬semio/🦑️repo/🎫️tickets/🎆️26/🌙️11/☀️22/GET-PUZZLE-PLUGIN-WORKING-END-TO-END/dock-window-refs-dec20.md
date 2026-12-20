# Dock window ownership refs

The shared ShellHost dock assembly dropped existing refs while constructing the panel reveal and tool effects. The effects capture these values for agent `focusWindow` admission and artifact route ownership checks. They could dereference `undefined` when those commands ran, including for a primary Puzzle window; this alone does not establish a failure of ordinary activation.

The dock model now returns the existing spawned-workspace and mounted-window refs from the core. The assembly passes those refs and existing spawned app and ID refs to panel reveal, and passes those refs plus the existing extra-window ref to the artifact route effect. No replacement stores or fallback identities were introduced.

The renderer Vitest owner configuration extended only its include list for a focused assembly forwarding test and existing mounted panel admission tests: 2 files, 3 tests passed. The owner configuration's normal include list did not select those co-located files. The added test checks that the actual assembly forwards the same ref objects to both hooks; the existing mounted tests exercise primary and spawned window admission and focus.

Artifact route's own Bun suite could not load: capacity-admitted native run `20261220T071833907Z-2-kjcbsk` reported missing export `bridgeOwnedDocumentIdV1` from `spawned-program`, before any test. It cannot run under the renderer Vitest fallback because it imports `bun:test` and `bun:sqlite`. This is a separate unresolved blocker. The separate panel-hosting type errors were not changed.
