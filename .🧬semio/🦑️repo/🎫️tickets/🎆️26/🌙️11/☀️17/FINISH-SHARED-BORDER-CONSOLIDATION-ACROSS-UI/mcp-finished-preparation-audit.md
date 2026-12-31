# MCP finished-preparation diagnostic

`🌉️mcp/📡️stdio/🎟️capacity/🧠️finished/🟦️.ts:8` imports `McpFinishedPreparationV1` from `../flight.ts`, but the current `flight.ts` exports no such type. Its `runMcpPreparationFlightV1` has five parameters and does not consult the `holds` or `keep` methods offered by the finished object. A search of the MCP TypeScript tree found no production imports of `createMcpFinishedPreparationV1`, `publishedMcpDigestV1`, `mcpPreparationKeyV1` or `runMcpPreparationFlightV1`; the callers found are tests.

At inspection `git status --short` showed `🧠️finished/` as untracked and `git ls-tree -r HEAD` had no entries under that path. It is not the previously verified staged-deleted, exact-HEAD restored-copy case. Other capacity files have concurrent staged and unstaged changes, so an untracked module may be in-flight work; the source evidence does not establish an intentional decision to abandon the finished cache.

The active launcher has a different visible route: `🌉️mcp/🟦️.ts:90,103–104,165–174` stages through `stageMcpBinaryAsync` and uses `withAdmittedPublishedCargoExecutableV1` to hold an admitted executable and its receipt; the serving path checks or snapshots the receipt before adopting a publication (`:198–205,233–252`). Its tests include `🌉️mcp/🧪️tests/🔭️publication-observe/🟦️.ts` and `🔭️publication-revalidate/🟦️.ts`. This establishes a current serving/publication lane, not equivalence to the proposed finished-input cache or proof that identical inputs never cause a rebuild.

Focused runtime reproduction (temporary artifacts were directed to the ticket generated folder):

```sh
SEMIO_TEST_ARTIFACT_DIR='<ticket>/🗑️generated' repo tools exec --light bun -- test './🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📡️stdio/🎟️capacity/🧠️finished/🧪️tests/🟦️.test.ts' './🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📡️stdio/🎟️capacity/🧪️tests/flight.test.ts'
```

The combined run gave 12 passes and three failures. Two finished-cache cases expected one and two builds but observed two and three: the test passes a sixth `finished` argument that the five-argument flight ignores. The flight fixture's `unknown inputs` case expects zero scheduled calls but observed one; its current implementation schedules an `unverified:` unique flight. These are independently reproducible contract disagreements, not just a missing type import.

Recommended next step: determine the owner of the untracked finished-cache work and either complete its contract and actual integration with the existing admitted-publication authority, or retire the unfinished module and companion expectations as one coordinated change. Do not add a type-only compatibility declaration: that suppresses one error while leaving the failing reuse behavior unchanged. Do not infer from receipt admission alone that this cache is semantically replaced. No production files were changed in this audit.
## Tracked flight verification

The tracked flight helper reserves a separate scheduler turn when it has no verified identity. This preserves admission and prevents sharing unnamed work. It also checks cancellation after scheduling and after the final identity read. The new late-cancellation test failed before the change. All six tracked flight tests now pass with 48 assertions. The untracked finished-preparation experiment still has no active launcher call site.
