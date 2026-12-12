/** 🧩 Overlays rerun rows onto a full run: node fx-merge.mjs <outDir> <fullRunDir> <overlayDir>... (later overlays win; each dir holds 2d|3d/results.jsonl). */
import fs from "node:fs";
const [out, full, ...over] = process.argv.slice(2);
for (const app of ["2d", "3d"]) {
  const m = new Map();
  for (const d of [full, ...over]) { const f = `${d}/${app}/results.jsonl`; if (!fs.existsSync(f)) continue; for (const l of fs.readFileSync(f, "utf8").trim().split("\n")) { const r = JSON.parse(l); if (r.status !== "BOOT-HANG" && !/boot$/.test(r.id)) m.set(r.id, r); } }
  fs.mkdirSync(`${out}/${app}`, { recursive: true });
  fs.writeFileSync(`${out}/${app}/results.jsonl`, [...m.values()].map(r => JSON.stringify(r)).join("\n") + "\n");
}
