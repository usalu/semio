import { execFileSync } from "node:child_process";
import { readFileSync, statSync } from "node:fs";
import { pathToFileURL } from "node:url";
import { scan } from "./mirror.mjs";
const root = process.argv[2];
const m = await import(pathToFileURL(root + "/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📥️inference/🟨️.mjs").href);
const files = execFileSync("git", ["-C", root, "ls-files", "-z"], { maxBuffer: 1 << 28 }).toString().split("\0").filter(f => /\.[cm]?[jt]sx?$/.test(f) && !f.includes("/🎫️tickets/") && !/\.d\.[cm]?ts$/.test(f));
const counts = { files: 0, command: 0, all: 0 }, shown = [];
const key = list => JSON.stringify([...new Set(list)].sort());
for (const file of files) {
  let source; try { if (statSync(root + "/" + file).size > 1.5e6) continue; source = readFileSync(root + "/" + file, "utf8"); } catch { continue; }
  counts.files++;
  for (const [scope, ts, types] of [["command", m.runtimeModuleSourceImports, false], ["all", m.moduleSourceImports, true]]) {
    const want = ts(file, source), got = scan(source, types);
    if (key(want) === key(got)) continue;
    counts[scope]++;
    const missing = want.filter(x => !got.includes(x)), extra = [...new Set(got.filter(x => !want.includes(x)))];
    shown.push({ scope, file, missing, extra });
  }
}
console.log(JSON.stringify(counts), "missing-in-scanner files:", shown.filter(r => r.missing.length).length);
for (const r of shown.filter(r => r.missing.length).slice(0, 40)) console.log("MISS", r.scope, r.file, JSON.stringify(r.missing.slice(0, 2).map(x=>x.slice(-60))));
for (const r of shown.filter(r => r.extra.length && !r.missing.length).slice(0, 8)) console.log("EXTRA", r.scope, r.file.slice(-90), JSON.stringify(r.extra.slice(0, 3)));
