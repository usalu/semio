# WGPU Palette Failure Recovery

The Search activation owner resolves one selected row into a single typed admission and parses serialized command invocations before changing palette state. An invalid index or command parse failure returns before closing. Once admitted, it closes the palette using the shared focus-retirement helper, clears query and selection, consumes the admission once, and forwards any dispatch failure through the existing notice funnel while returning the same error. Keyboard, Chrome pointer release, accessibility, and shell-hit routes pass the input owner to that boundary.

The native shell test for the staged command uses the existing language-neutral palette fixture and drives keyboard Enter against a real document-retirement refusal. It checks rollback, exact returned failure, notice, closed palette and focus reset, then verifies a successful retry. Another keyboard test checks invalid-index preservation. These tests are authored but not yet verified by this investigation; Rust execution is coordinated by the parent.

This change executes within the original interaction turn. It does not establish a presentation before slow or blocked command execution, and the candidate-specific presentation gate remains outstanding as recorded in `wgpu-palette-presentation-gate-2026-12-10.md`.
