#!/usr/bin/env repo
import { join } from "node:path";
import { runOwnedCommand } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️execution/🟦️.ts";
import { receiveOrOpenScriptProcessInvocationV1, scriptInvocationBudget } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { withRootCommandCapacityV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🟦️.ts";

const args = process.argv.slice(2);
if (args.length !== 1 || !["chromium", "firefox", "webkit"].includes(args[0]!)) throw Error("Pass chromium, firefox, or webkit.");
await receiveOrOpenScriptProcessInvocationV1(process.env, "procedural:native-capabilities", invocation =>
  withRootCommandCapacityV1("root:procedural browser capability", async environment =>
    runOwnedCommand(process.execPath, [join(import.meta.dirname, "native-capability-probe.mjs"), ...args], process.cwd(), "native browser capability", scriptInvocationBudget(invocation, 0), { env: { ...process.env, ...environment }, signal: invocation.control.signal }),
    { megabytes: 1024, signal: invocation.control.signal }),
);
