# Renderer reconciliation test repair

The managed-light Vitest run using the WGPU renderer's own configuration reproduced three stale source-location assertions. Interactive tree row synchronization lives in the interactive-state-sync module. The ingress-generation rule lives in the surface registry and is still used by the browser producer. React tree windows call the shared intent adapter, where the fixture-driven command now runs.

The existing language-neutral fixture continues to check tree layout, admission, and an authored action scope different from its document controller. The wiring fixture now names the production modules that own the rules. The interactive sync check requires the actual phase branches, and the React check requires the live shell forwarding call and executes the same adapter against the neutral select fixture.

The WGPU Vitest run passed all 11 tests after the repair, compared with eight passes and three failures before it. This verifies the renderer contracts exercised by the suite. Fresh FEM browser playback still depends on the new issued guest.

The React input ledger and action argument gate passed all 70 tests together with the repository's long Vitest policy and jsdom environment. The direct Bun run did not provision jsdom, and the default Vitest discovery profile excluded these suites. The renderer's authored React config and an explicit repository Vitest policy selected both exact tests.
