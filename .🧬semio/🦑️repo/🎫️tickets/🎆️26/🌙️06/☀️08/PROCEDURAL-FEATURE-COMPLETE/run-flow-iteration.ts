import assert from "node:assert/strict";
import { runOwnedCommand } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️execution/🟦️.ts";
import { receiveOrOpenScriptProcessInvocationV1, scriptInvocationBudget } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { withRootCommandCapacityV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🟦️.ts";

const [, , snapshot] = process.argv;
assert(snapshot && process.argv.length === 3, "Pass exactly one managed source snapshot");
await receiveOrOpenScriptProcessInvocationV1(process.env, "procedural:warm-flow", (invocation) =>
  withRootCommandCapacityV1("root:procedural warm Flow", async (capacity) => {
    assert(capacity.SEMIO_HOST_CAPACITY_GRANT, "Expected the live root capacity grant");
    await runOwnedCommand(
      "repo",
      ["./📜️script.ts", "components", "iterate", "flow", "--source-snapshot", snapshot],
      process.cwd(),
      "root:procedural warm Flow",
      scriptInvocationBudget(invocation, 0),
      { env: { ...process.env, ...capacity, SEMIO_BUILD_MODE: "prototype", SEMIO_OWNED_SOURCE_SNAPSHOT: snapshot, SEMIO_TICKET_DIR: import.meta.dirname }, signal: invocation.control.signal },
    );
  }, { megabytes: 4096, retainReservation: true, signal: invocation.control.signal }),
);
