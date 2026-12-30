import {readFileSync, writeFileSync} from "node:fs";
const root = "✏️s/🔌️plugins/🔋️energy";
const found = Bun.spawnSync(["rg", "-l", '"air_loops"', root, "-g", "*.json"]);
if (found.exitCode !== 0) throw new Error(new TextDecoder().decode(found.stderr));
let files = 0, models = 0;
for (const path of new TextDecoder().decode(found.stdout).trim().split("\n")) {
  const source = readFileSync(path, "utf8");
  let at = 0;
  const insertions: number[] = [];
  const ws = () => { while (/\s/.test(source[at] ?? "") && at < source.length) at++; };
  const string = () => { const start = at++; while (at < source.length) { if (source[at++] === "\\") at++; else if (source[at - 1] === '"') return JSON.parse(source.slice(start, at)); } throw new Error(path); };
  const value = (): void => {
    ws();
    if (source[at] === '"') { string(); return; }
    if (source[at] === "{") {
      at++; ws(); const keys = new Map<string, number>();
      while (source[at] !== "}") {
        const keyAt = at, key = string(); keys.set(key, keyAt); ws(); if (source[at++] !== ":") throw new Error(path); value(); ws();
        if (source[at] === ",") { at++; ws(); } else break;
      }
      if (source[at++] !== "}") throw new Error(path);
      if (["site", "zones", "air_loops", "plant_loops", "schedules"].every(key => keys.has(key)) && !keys.has("air_system_designs")) insertions.push(keys.get("air_loops")!);
      return;
    }
    if (source[at] === "[") { at++; ws(); while (source[at] !== "]") { value(); ws(); if (source[at] === ",") { at++; ws(); } else break; } if (source[at++] !== "]") throw new Error(path); return; }
    while (at < source.length && !/[\s,}\]]/.test(source[at])) at++;
  };
  value();
  if (!insertions.length) continue;
  let result = source;
  for (const pos of insertions.sort((a,b) => b-a)) {
    const lineStart = source.lastIndexOf("\n", pos - 1) + 1;
    const indent = source.slice(lineStart, pos);
    const separator = /^\s*$/.test(indent) && lineStart > 0 ? `"air_system_designs": [],\n${indent}` : '"air_system_designs": [], ';
    result = result.slice(0, pos) + separator + result.slice(pos);
  }
  JSON.parse(result);
  writeFileSync(path, result);
  files++; models += insertions.length;
}
console.log(`Updated ${models} embedded models in ${files} files`);
