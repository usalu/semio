import { join } from "node:path";

const root = process.cwd(), manifest = join(import.meta.dir, "catalog-workflow-encoder", "Cargo.toml");
const { runToolV1, createToolAdmissionV1 } = await import(join(root, "🧰️framework/🔨️modules/🏃️process/🧰️tools/🟦️.ts"));
const { BUILD_HOST_CAPACITY_POLICY_V1 } = await import(join(root, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🟦️.ts"));
const controller = new AbortController(), stop = () => controller.abort();
process.once("SIGINT", stop); process.once("SIGTERM", stop);
try {
  const result = await runToolV1("cargo", ["metadata", "--locked", "--offline", "--no-deps", "--format-version", "1", "--manifest-path", manifest], { caller: import.meta.url, root, capture: true, check: false, maxBuffer: 128 * 1024 * 1024, signal: controller.signal, admission: createToolAdmissionV1(BUILD_HOST_CAPACITY_POLICY_V1, { environment: process.env }) });
  console.log(JSON.stringify({status: result.status, stderr: result.stderr, stdoutBytes: Buffer.byteLength(result.stdout)}));
  if (result.status !== 0 || result.signal !== null) process.exitCode = 1;
} finally { process.removeListener("SIGINT", stop); process.removeListener("SIGTERM", stop); }
