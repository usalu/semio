import { open } from "node:fs/promises";
import { join } from "node:path";

const id = process.argv[2] ?? "";
if (!/^\d{8}T\d{9}Z-\d+-[a-z0-9]+$/u.test(id)) throw Error("A repo run ID is required");
const log = await open(join(".cache", "f", "runs", id, "output.log"), "r");
try {
  const { size, mtime } = await log.stat();
  const bytes = Buffer.alloc(Math.min(size, 24 * 1024));
  const { bytesRead } = await log.read(bytes, 0, bytes.length, size - bytes.length);
  const lines = bytes.subarray(0, bytesRead).toString().trimEnd().split("\n");
  console.log(JSON.stringify({ id, bytes: size, mtime, last: lines.slice(-14).map(line => line.slice(0, 420)) }));
} finally {
  await log.close();
}
