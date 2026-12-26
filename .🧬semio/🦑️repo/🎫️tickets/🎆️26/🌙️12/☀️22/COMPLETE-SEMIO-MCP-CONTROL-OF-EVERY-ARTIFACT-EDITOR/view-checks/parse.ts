/** 🔎️ Parses every TypeScript file of .cache/live-tree/view with Bun and compares each fault with live and live-next: bun parse.ts */
import { readdirSync, readFileSync, existsSync } from "node:fs";
const root = "/Users/ueli/Documents/semio/", view = root + ".cache/live-tree/view/";
const ts = new Bun.Transpiler({ loader: "ts" }), tsx = new Bun.Transpiler({ loader: "tsx" });
const fault = (path: string) => { try { (path.endsWith("x") ? tsx : ts).transformSync(readFileSync(path, "utf8")); return ""; } catch (error: any) { const all = error?.errors ?? [error]; return all.slice(0, 2).map((e: any) => `${e.position?.line ?? "?"}: ${e.message ?? e}`).join(" | "); } };
let count = 0; const bad: string[] = [];
const walk = (folder: string) => { for (const entry of readdirSync(folder, { withFileTypes: true })) { const path = folder + "/" + entry.name; if (entry.isDirectory()) { if (!["node_modules", "target", ".git", "🗑️generated"].includes(entry.name)) walk(path); } else if (/\.tsx?$/.test(entry.name) && !entry.name.endsWith(".d.ts")) { count++; const f = fault(path); if (f) { const p = path.slice(view.length); bad.push(`${p}\n     view ${f}\n     live ${existsSync(root + p) ? fault(root + p) || "parses" : "not there"}; live-next ${existsSync(root + ".cache/native-mcp/live-next/" + p) ? fault(root + ".cache/native-mcp/live-next/" + p) || "parses" : "not there"}`); } } } };
for (const top of ["🧰️framework", "🌎️hub", "✏️s"]) walk(view + top);
console.log(count, "TypeScript files,", bad.length, "do not parse"); for (const b of bad) console.log(b);
