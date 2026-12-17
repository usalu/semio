/** 🧪 Runs the existing stage test function with local serialization diagnostics. */
import "./trace-serialization-fault.ts";
import { resolve } from "node:path";

const root = process.cwd();
const script = resolve(root, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run/⌨️command/🟦️.ts");
const { runStageCliV1 } = await import(script);
process.exitCode = await runStageCliV1(root, process.argv.slice(2), process.env);
