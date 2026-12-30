# Interpreter activation fixture

The imported `🧪️tests/♿️surface-focus/activation.json` was absent from the live tree and Git history. Reconstructed a neutral nine-case matrix from the canonical `startsControlActivation` contract: plain Enter and Space activate; unrelated, composing, repeated and modified Enter do not. This is a new contract-derived fixture, not a byte-for-byte historical recovery. The focused DOM KeyboardEvent test in `🧪️interpreter-activation.test.ts` passed 9/9 against the real helper using jsdom and the ticket Vitest config.

The actual table row handler in `🧱️node-tree/🟦️.tsx` checks composition but currently handles Enter or Space without checking repeat or modifiers. Therefore the table’s existing fixture-driven test is expected to fail those cases; this is a source comparison, not a claimed table test run. The separate surface-focus suite also reads a missing `focus-handoff.json`; neither that unrelated fixture nor production behavior was changed here. The exact table/surface integration tests remain necessary after their missing inputs are restored.

## Integration and focus handoff

The actual rendered table test reproduced five failures (repeat and four modifiers). Its row handler now calls the same `startsControlActivation` helper as surface controls, preserving shortcuts and rejecting duplicate activation. All nine rendered-table cases and all nine independent helper cases pass; strict TypeScript for the node-tree module and imports passes.

Restored the missing `focus-handoff.json` from its existing assertion contract with focused surface and outside focus for both 3D-to-2D and 2D-to-3D transitions. These are contract-derived cases, not historical bytes. The actual surface-focus suite, rendered table cases and helper cases pass together: 51 tests across three files.
