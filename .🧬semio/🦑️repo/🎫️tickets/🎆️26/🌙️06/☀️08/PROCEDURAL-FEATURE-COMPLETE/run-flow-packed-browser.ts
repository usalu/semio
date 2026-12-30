#!/usr/bin/env repo
import { join } from "node:path";
import { runOwnedCommand } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️execution/🟦️.ts";
import { receiveOrOpenScriptProcessInvocationV1, scriptInvocationBudget } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { withRootCommandCapacityV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🟦️.ts";
await receiveOrOpenScriptProcessInvocationV1(process.env, "procedural:packed-flow-proof", invocation =>
  withRootCommandCapacityV1("root:procedural packed Flow browser", environment =>
    runOwnedCommand(process.execPath, [join(import.meta.dirname, "flow-packed-fcd-browser.mjs"), ...process.argv.slice(2)], process.cwd(), "root:procedural packed Flow browser", scriptInvocationBudget(invocation, 0), { env: { ...process.env, ...environment }, signal: invocation.control.signal }),
    { megabytes: 1024, signal: invocation.control.signal }));
