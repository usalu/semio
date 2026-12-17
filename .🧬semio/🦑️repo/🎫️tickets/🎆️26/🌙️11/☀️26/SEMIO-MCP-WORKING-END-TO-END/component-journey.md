# Declared Capability Journey Matrix

The current inventory retains each authored window action separately with its app and window-kind provenance. An app action and multiple window actions may share one qualified ID; `component-authored-inventory-oracle.py` counts these groups rather than treating them as duplicate catalog entries. These are structural declaration rows, not the compiler's deduplicated and audience-filtered projection or evidence of entitlement. Previously generated inventories and their counts remain historical observations.

The inventory reconciles against both generated registry forms, each with 75 matching unique publisher IDs. SQLite and Python agree on 13,191 command or action rows across 12,764 qualified IDs. Of those, 208 IDs recur across declarations. The inventory also contains 792 windows and 303 selection interactions. Each registry read verifies its schema shape, roster equality and publisher uniqueness. Model admission is verified separately.

The inventory joins the component registry to each publisher's authored descriptor and lists plugin, app and mode commands, actions, window kinds and their interaction references. Every declaration starts uncovered. Mounted windows, selections and artifact lifecycles require their own runtime evidence.

The executable whitelist contains three authored, isolated artifact journeys.

- `note-add-block` runs the existing `e2e-actions` flow. Its instrumented verifier requires the exact Note command and input, a successful invocation, matching revision transitions and snapshot changes through undo and redo.
- `note-grid-visible` runs the Note grid command with no attached shell. It verifies the guest's document-write receipt and an advancing revision on the exact prepared artifact.
- `bim-create-workset` runs the existing `e2e-bim-mutation` flow. Its instrumented verifier requires the exact BIM command and input, a changed revision and the authored workset in the persisted snapshot.

Each case uses a fresh ticket-local workspace and marks its exact command `passed-headless` on success. Mounted windows and selections require separate runtime evidence.

From the checkout root, print the declaration inventory without running a gateway:

```sh
repo tools exec --light python3 -- -B '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/SEMIO-MCP-WORKING-END-TO-END/component-journey.py'
```

Run the Note case using the retained native executable:

```sh
repo tools exec --light python3 -- -B '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/SEMIO-MCP-WORKING-END-TO-END/component-journey.py' --run note-add-block --binary '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/SEMIO-MCP-WORKING-END-TO-END/🗑️generated/coverage-native-target/debug/semio-os-mcp'
```

Replace `note-add-block` with `bim-create-workset` for BIM, after the current BIM work finishes. Each run keeps its matrix, instrumented replies, stderr and workspace in a unique directory under `🗑️generated`; failures do not mark a command passed. The executable and model manifests must already exist.

The portable fixture checks passed. The inventory-only run identified 75 publishers; staged descriptors supplied 172 BIM and 78 Note command/action rows, while the other 73 publisher inventories remained unknown. No live journey was launched for this change. Follow-up: add independently authored safe inputs and semantic output checks for further declarations, stage remaining publishers, and separately drive real mounted windows and local selection through the owning shell rather than interpreting a headless or mocked result as UI coverage.
## Authored inventory before publication

The inventory now resolves each registered crate to its committed component descriptor and verifies the exact publisher ID. The SQLite check matches all 75 publisher IDs to the generated registry and counts 10,020 command and action declarations, 792 window-kind declarations, and 303 window interaction declarations. Two publishers have prepared model bytes in the audited roster. The inventory labels authored surfaces uncovered until the exact journey passes. Live execution still requires the staged model to name the same crate and publisher and its descriptor to expose the selected command. Four focused journey tests passed, including authored coverage for WFC without an admitted model.

## Live Build44 replay

The explicit retained executable passed the Note grid command with one guest document operation and the same artifact cursor advancing from 1 to 2. The BIM create-workset replay passed all eight calls and verified both the revision change and the fixture's workset event in the persisted snapshot. These are exact headless command results for the two currently prepared publishers. Native mounted windows, selections, and the stock launcher remain separate acceptance checks.

