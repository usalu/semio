import { resolve } from "node:path";
const root="🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📡️stdio/";
const child=Bun.spawn([process.execPath,"test",...[
 "🚪️gateway/🧪️tests/warm-readiness.test.ts",
 "🚪️gateway/🧪️tests/protocol-ready.test.ts",
 "🚪️gateway/🧪️tests/async-settlement.test.ts",
 "🎟️capacity/🧪️tests/serving.test.ts",
].map(path=>resolve(root+path))],{stdout:"inherit",stderr:"inherit"});
process.exitCode=await child.exited;
