import { createHash } from "node:crypto";

export const storage = "🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/";
export const command = "🧹️cleanup/🎛️command/🟦️.ts";
export const claim = "🌱️birth/🧾️claim/🟦️.ts";
export const funded = "🧹️cleanup/🎛️command/🪦️funded-retirement/";
export const files = [
  "🟦️.ts",
  "🔣️schema.json",
  "🧪️tests/🔣️.json",
  "🧪️tests/🟦️.test.ts",
  "📓️intent/🟦️.ts",
  "📓️intent/🔣️schema.json",
  "📓️intent/🧪️tests/🟦️.test.ts",
].map(file => funded + file);

export function sha(bytes: Uint8Array): string {
  return createHash("sha256").update(bytes).digest("hex");
}

export function readPeer(paths: string[]): Map<string, Buffer> {
  const request = JSON.stringify({ paths: paths.map(path => storage + path) });
  const reply = Bun.spawnSync(["repo", "fleet", "mesh", "call", "g1-m14", "read", "--language=en", "--input=" + request], {
    stderr: "pipe",
    timeout: 35000,
  });
  const stdout = reply.stdout.toString();
  if (!reply.success) throw new Error("Peer mesh read failed: " + reply.stderr.toString().slice(-350));
  const result = JSON.parse(stdout.slice(stdout.indexOf("{"), stdout.lastIndexOf("}") + 1));
  if (result.ok !== true || result.target !== "g1-m14" || result.verb !== "read" ||
      result.result?.version !== 1 || result.result?.rest?.length !== 0 ||
      result.result?.rows?.length !== paths.length) {
    throw new Error("Peer read did not return the exact complete requested paths.");
  }
  const bytes = new Map<string, Buffer>();
  for (const row of result.result.rows) {
    const path = row.path?.slice(storage.length);
    if (!row.path?.startsWith(storage) || !paths.includes(path) || bytes.has(path) || typeof row.base64 !== "string") {
      throw new Error("Unexpected peer read row: " + String(row.path));
    }
    const content = Buffer.from(row.base64, "base64");
    if (content.length !== row.bytes || sha(content) !== row.sha256) {
      throw new Error("Peer file length or SHA-256 mismatch: " + path);
    }
    bytes.set(path, content);
  }
  return bytes;
}
