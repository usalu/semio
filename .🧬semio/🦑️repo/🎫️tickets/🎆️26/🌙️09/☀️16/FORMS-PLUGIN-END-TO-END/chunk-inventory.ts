/** 🧪️ Verifies the staged gzip and measures authenticated chunk inventories without writing payload copies. */
import { readFile, writeFile } from "node:fs/promises";
import { createHash } from "node:crypto";
import { join, resolve } from "node:path";
import { readStaticSitePartV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🛰️routes/🟦️.ts";

const root = resolve(process.argv[2] ?? "../forms.semio-tech.com");
const manifest = JSON.parse(await readFile(join(root, "semio-site.json"), "utf8"));
const files = manifest.files.filter((row: any) => row.load === "startup");
if (manifest.release !== "80f921de1f7e" || files.length !== 1) throw Error("Expected staged Forms release and one startup core");
const file = files[0], whole = createHash("sha256"), sizes = [1, 2, 4].map(n => n * 1024 * 1024);
const rows = sizes.map(size => ({ size, pending: Buffer.alloc(size), used: 0, parts: [] as { bytes: number; sha256: string }[] }));
let total = 0;
for (const part of file.parts) {
  const relative = decodeURIComponent(new URL(part.path, "https://local.invalid").pathname).replace(/^\//u, "");
  if (!relative.startsWith("r/80f921de1f7e/semio-parts/") || relative.includes("..")) throw Error("Invalid part path");
  const input = await readFile(join(root, relative));
  const checked = await readStaticSitePartV1(part, new Response(input));
  const bytes = Buffer.from(await checked.arrayBuffer());
  whole.update(bytes); total += bytes.length;
  for (const row of rows) {
    for (let at = 0; at < bytes.length;) {
      const n = Math.min(row.size - row.used, bytes.length - at);
      bytes.copy(row.pending, row.used, at, at + n); row.used += n; at += n;
      if (row.used === row.size) { row.parts.push({ bytes: row.used, sha256: createHash("sha256").update(row.pending).digest("hex") }); row.used = 0; }
    }
  }
  console.log(`Verified ${total}/${file.bytes} bytes`);
}
if (total !== file.bytes || whole.digest("hex") !== file.sha256) throw Error("Original gzip digest differs");
for (const row of rows) if (row.used) row.parts.push({ bytes: row.used, sha256: createHash("sha256").update(row.pending.subarray(0, row.used)).digest("hex") });
const result = { release: manifest.release, bytes: total, sha256: file.sha256, originalParts: file.parts.length, candidates: rows.map(({size,parts}) => ({size, requests:parts.length, parts})) };
await writeFile(join(import.meta.dir, "🗑️generated", "chunk-inventories.json"), JSON.stringify(result, null, 2) + "\n");
console.log(JSON.stringify({bytes:total, candidates:result.candidates.map(({size,requests})=>({size,requests}))}));
