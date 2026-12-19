/** 📊️ Attributes the bytes of the entry chunk to the source files of its sourcemap (generated segment lengths, summed per source) and lists the largest, with their gzip share estimated at the chunk's ratio. Usage: node entrybreakdown.mjs <dist> [top] */
import { readFileSync, readdirSync } from "node:fs";
import { gzipSync } from "node:zlib";
import { join } from "node:path";
const [dist, top = "40"] = process.argv.slice(2);
const assets = join(dist, "assets");
const js = readdirSync(assets).find((f) => f.startsWith("🌐️-") && f.endsWith(".js"));
const code = readFileSync(join(assets, js), "utf8");
const map = JSON.parse(readFileSync(join(assets, js + ".map"), "utf8"));
const B64 = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
const decode = (seg) => { const out = []; let shift = 0, value = 0; for (const ch of seg) { const d = B64.indexOf(ch); value += (d & 31) << shift; if (d & 32) shift += 5; else { out.push(value & 1 ? -(value >> 1) : value >> 1); value = 0; shift = 0; } } return out; };
const lines = code.split("\n");
const sizes = new Map();
let source = 0;
map.mappings.split(";").forEach((line, li) => {
  let col = 0; const segs = line.split(",").filter(Boolean).map((s) => { const v = decode(s); col += v[0]; if (v.length > 1) source += v[1]; return { col, source: v.length > 1 ? source : -1 }; });
  segs.forEach((seg, i) => { const end = i + 1 < segs.length ? segs[i + 1].col : (lines[li] ?? "").length; if (seg.source >= 0) sizes.set(seg.source, (sizes.get(seg.source) ?? 0) + Math.max(0, end - seg.col)); });
});
const total = code.length, gz = gzipSync(code).length;
const rows = [...sizes.entries()].map(([i, n]) => [map.sources[i].replace(/^(\.\.\/)+/, ""), n]).sort((a, b) => b[1] - a[1]);
console.log(`entry ${js} raw ${total} gz ${gz}`);
for (const [name, n] of rows.slice(0, Number(top))) console.log(String(n).padStart(8), String(Math.round((n / total) * gz)).padStart(7), name.slice(-110));
