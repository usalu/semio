import { open, readdir, stat } from "node:fs/promises";
import { join } from "node:path";

const root = join(".cache", "f", "host-log");
const rows = [];
for (const name of (await readdir(root)).filter(name => /^host-[a-f0-9]+\.log$/u.test(name))) {
  const path = join(root, name);
  const candidate = await stat(path).catch(() => undefined);
  if (candidate?.isFile()) rows.push({ path, name, size: candidate.size, changed: candidate.mtime });
}
for (const row of rows.sort((a, b) => +b.changed - +a.changed).slice(0, 5)) {
  const f = await open(row.path, "r");
  try {
    const bytes = Buffer.alloc(Math.min(row.size, 8 * 1024));
    const { bytesRead } = await f.read(bytes, 0, bytes.length, row.size - bytes.length);
    console.log(JSON.stringify({ name: row.name, changed: row.changed, size: row.size, last: bytes.subarray(0, bytesRead).toString().trimEnd().split("\n").slice(-3).map(line => line.slice(0, 450)) }));
  } finally { await f.close(); }
}
