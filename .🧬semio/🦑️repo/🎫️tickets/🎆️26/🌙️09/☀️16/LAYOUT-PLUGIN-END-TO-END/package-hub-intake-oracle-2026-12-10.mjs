import { readFile } from "node:fs/promises";
import { blake3 } from "@noble/hashes/blake3.js";
const rows = JSON.parse(await readFile("🌎️hub/🗄️stores/🧪️tests/🔬️unit/📋️blob.json", "utf8"));
for (const row of rows) {
  const bytes = row.pattern === "hello" ? new TextEncoder().encode("hello") : Uint8Array.from({ length: row.length }, (_, i) => i % 251);
  const digest = Array.from(blake3(bytes), byte => byte.toString(16).padStart(2, "0")).join("");
  if (digest !== row.blake3) throw new Error(row.name);
  process.stdout.write(row.name + ": " + digest + "\n");
}
