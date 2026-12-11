import { join } from "node:path";

const { runToolV1, createToolAdmissionV1 } = await import(join(process.cwd(), "🧰️framework/🔨️modules/🏃️process/🧰️tools/🟦️.ts"));
const { BUILD_HOST_CAPACITY_POLICY_V1 } = await import(join(process.cwd(), "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🟦️.ts"));
if (typeof createToolAdmissionV1(BUILD_HOST_CAPACITY_POLICY_V1, { environment: process.env }) !== "function") throw new Error("Capacity admission unavailable");
const result = await runToolV1("cargo", ["--version"], { caller: import.meta.url, root: process.cwd(), capture: true, heavy: false });
process.stdout.write(JSON.stringify({ status: result.status, stdout: result.stdout, stderr: result.stderr }) + "\n");
