# Remodel dev route evidence

The four `dev-route` tests initially failed: the Vite builder delegates to a shared options function, the old catalog JSON is absent, the ambient generated plugin inventory contains Block and Nest but not Remodel, and the authored `remodel-hub` row was missing.

The Hub preflight `📓️hub-acceptance-preflight-2026-12-22.md` documents the hosted route as intentional. Restored its Cargo metadata with the existing hosted contribution, Space owner, Remodel guest, and ports 6065/6165. The independent TOML parser and production playground parser both check that declaration. The tests capture the actual shared Vite options and use the neutral fixture for the session and catalog planners; Graphlib independently checks hosted reachability with an unrelated plugin present. These tests do not prove the presence or correctness of compiled descriptors, generated publications, or a running browser.

Verification from the repository root:

- `repo tools exec bun -- x --no-install vitest run --config '✏️s/🔌️plugins/📸️remodel/🧪️tests/🎚️config/🟦️.ts' dev-route`: 4 passed.
- `repo tools exec bun -- test './.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END/🧪️remodel-vite-release-scope.test.ts'`: 7 passed.

The generated catalog is shared mutable output and was not rewritten. A real hosted session still requires a newly prepared catalog and matching built components.

## Separate unresolved boot and release problems

- `✏️s/🧑‍💻dev/🎭️variants/📸️remodel/🚀️entry/🟦️.ts` supplies `product`, but `bootFrameworkOsDev` does not declare it, the React renderer does not forward it, and `ShellHostPortsV1` lacks it even though the Shell reads `execution.hostPorts?.product`. Thus the authored product is not shown to reach the Shell. Blocker `g1-m01-193`.
- The Remodel release config uses `📦️release.ts`, which reads its supplied ambient inventory and selects production components from it. Unlike the newer local-site dev builder it neither substitutes a staged catalog module nor supplies a staged inventory. With the currently unrelated ambient inventory, an actual Remodel release cannot be inferred from the green synthetic planner tests. Blocker `g1-m01-194`.

Both findings need the owning shared framework/build workstream; no shared framework source was edited here.
