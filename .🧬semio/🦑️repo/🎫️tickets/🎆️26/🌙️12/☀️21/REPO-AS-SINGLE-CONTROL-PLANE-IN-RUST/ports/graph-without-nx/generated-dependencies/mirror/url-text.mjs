// 🔤️ usage: node url-text.mjs <tree> <tree>/…/mirror/urls.mjs <url-text-paths.json> [--write]: the files whose URL paths the Rust reads from text only.
import { execFileSync } from "node:child_process";
import { existsSync, readFileSync, statSync, writeFileSync } from "node:fs";
import { dirname, join, relative, resolve } from "node:path";
import { pathToFileURL } from "node:url";
const root = process.argv[2], mirror = process.argv[3];
const m = await import(pathToFileURL(root + "/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📥️inference/🟨️.mjs").href);
let text = readFileSync(mirror, "utf8");
text = text.slice(0, text.indexOf("const files = execFileSync")).replace(/^const m = .*$/m, "").replace(/^const root = .*$/m, "").replace(/^import .*$/gm, "");
const urls = new Function(text + "; return urls;")();
const files = execFileSync("git", ["-C", root, "ls-files", "-z"], { maxBuffer: 1 << 28 }).toString().split("\0").filter(f => /\.[cm]?[jt]sx?$/.test(f) && !f.includes("/🎫️tickets/") && !/\.d\.[cm]?ts$/.test(f));
const rows = [];
for (const file of files) {
  let source; try { if (statSync(join(root, file)).size > 1.5e6) continue; source = readFileSync(join(root, file), "utf8"); } catch { continue; }
  const got = urls(source); if (!got.length) continue; const want = m.commandUrlReferences(file, source), extra = [...new Set(got.filter(x => !want.includes(x)))];
  if (!extra.length) continue;
  rows.push({ file, paths: extra.sort().map(path => { const target = relative(root, resolve(root, dirname(file), path.split(/[?#]/)[0])); const kind = !existsSync(join(root, target)) ? "absent" : statSync(join(root, target)).isFile() ? "file" : "directory"; return { path, target, kind }; }) });
}
for (const row of rows) row.widensWalk = row.paths.some(p => p.kind === "file" && p.target !== row.file);
const recorded = JSON.parse(readFileSync(process.argv[4], "utf8"));
const names = list => JSON.stringify(list.map(row => [row.file, row.paths.map(p => p.path + " " + p.kind), row.widensWalk]).sort());
const changed = names(recorded.files) !== names(rows);
if (process.argv[5] === "--write") writeFileSync(process.argv[4], JSON.stringify({ ...recorded, files: rows }, null, 1) + "\n");
else if (changed) { console.log("the recorded URL text paths no longer hold"); process.exitCode = 1; }
const all = rows.flatMap(r => r.paths.map(p => ({ file: r.file, ...p })));
console.log("files", rows.length, "widening a walk", rows.filter(row => row.widensWalk).length);
