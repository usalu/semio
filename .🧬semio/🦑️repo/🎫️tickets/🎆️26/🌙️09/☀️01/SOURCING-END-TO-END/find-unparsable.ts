/** 🧯️ Lists library source files the Bun transpiler cannot parse. */
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
const base = process.argv[2]!, bad: string[] = [];
const walk = (d: string): void => { for (const e of readdirSync(d, { withFileTypes: true })) { if (e.name === "node_modules" || e.name === ".cache") continue; const p = join(d, e.name); if (e.isDirectory()) walk(p); else if (/\.(?:ts|mjs|js|cjs)$/u.test(e.name)) { try { new Bun.Transpiler({ loader: p.endsWith(".ts") ? "ts" : "js", target: "bun" }).transformSync(readFileSync(p, "utf8")); } catch (error) { bad.push(p + " :: " + String(error).slice(0, 160)); } } } };
walk(base); console.log(bad.join("\n") || "none");
