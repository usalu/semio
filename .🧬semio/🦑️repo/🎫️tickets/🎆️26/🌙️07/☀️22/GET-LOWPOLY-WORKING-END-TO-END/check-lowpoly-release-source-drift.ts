import assert from "node:assert/strict";
import { existsSync, readFileSync } from "node:fs";
import { dirname, join } from "node:path";

const [sealed, ...option] = process.argv.slice(2);
assert(sealed && existsSync(sealed), "Expected a sealed source root");
const checkout = option.find(value => value.startsWith("--checkout="))?.slice("--checkout=".length) ?? ".";
assert(existsSync(checkout), "Expected a comparison checkout");
const roots = ["🧰️framework", "✏️s", "🌎️hub"];
const source = new Bun.Glob("**/*.{rs,toml}");
const excluded = /(?:^|\/)(?:\.git|\.cache|node_modules|target|🎯️target|🗑️generated|🤖️generated)(?:\/|$)/u;
const changed: string[] = [];
const added: string[] = [];
const removed: string[] = [];
let matched = 0;
for (const root of roots) {
  const local = new Set(source.scanSync({ cwd: join(checkout, root), dot: true }));
  const frozen = new Set(source.scanSync({ cwd: join(sealed, root), dot: true }));
  for (const relative of new Set([...local, ...frozen])) {
    if (excluded.test(relative)) continue;
    const path = join(root, relative);
    if (!local.has(relative)) removed.push(path);
    else if (!frozen.has(relative)) { added.push(path); changed.push(path); }
    else if (!readFileSync(join(checkout, path)).equals(readFileSync(join(sealed, path)))) changed.push(path);
    else matched += 1;
  }
}
console.log(JSON.stringify({ matched, changed, added, removed }));

if (option.includes("--parse")) {
  const paths = changed.filter(path => path.endsWith(".rs"));
  const failures: { path: string; error: string }[] = [];
  let cursor = 0;
  const parse = async () => {
    while (cursor < paths.length) {
      const path = paths[cursor++]!;
      const command = Bun.spawn(["repo","tools","exec","--light","rustup","--","run","nightly-2026-07-20","rustc","--edition=2021","-Zparse-crate-root-only",join(checkout, path)], { stdout:"pipe", stderr:"pipe" });
      const [code, error, output] = await Promise.all([command.exited,new Response(command.stderr).text(),new Response(command.stdout).text()]);
      if (code !== 0) failures.push({ path, error:(error+"\n"+output).trim() });
    }
  };
  await Promise.all([parse(),parse()]);
  console.log(JSON.stringify({ parsed:paths.length,failures }));
  process.exitCode = Number(failures.length > 0);
}
if (option.includes("--mounts")) {
  const dangling: { path: string; line: number; module: string; testOnly: boolean }[] = [];
  for (const path of changed.filter(path => path.endsWith(".rs"))) {
    const lines = readFileSync(join(checkout, path), "utf8").split("\n");
    for (const [index, line] of lines.entries()) {
      const match = line.match(/^\s*#\[path\s*=\s*"([^"]+\/[^"]+\.rs)"\s*\]\s*$/u);
      if (!match || match[1]!.startsWith(".") || !/^\s*(?:pub(?:\([^)]*\))?\s+)?mod\s+\w+\s*;/u.test(lines[index + 1] ?? "")) continue;
      const module = match[1]!;
      if (existsSync(join(checkout, dirname(path), module))) continue;
      const testOnly = lines[index - 1]?.includes("cfg(test)") === true;
      dangling.push({ path, line: index + 1, module, testOnly });
    }
  }
  console.log(JSON.stringify({ dangling }));
}
