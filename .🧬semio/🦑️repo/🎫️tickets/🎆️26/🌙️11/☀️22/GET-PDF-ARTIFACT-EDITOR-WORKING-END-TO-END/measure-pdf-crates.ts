import { crateTreeHostCfg, measureRustCrate } from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️authoring/📦️crate-tree/🗺️plan/📏️measure/🟦️.ts";
import { existsSync, readFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
const root = process.cwd(), pdf = resolve(root, "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf");
const budget = { files: 32, bytes: 262144 };
const cfg = [...crateTreeHostCfg(), "feature=testkit"];
async function measure(lib: string, test: boolean) {
  const entry = resolve(lib);
  return measureRustCrate(root, entry, test, new Map(), dirname(entry), cfg);
}
if (process.argv[2] === "all") {
  const members = [...readFileSync(resolve(pdf, "Cargo.toml"), "utf8").matchAll(/^\s+"([^"]+)",?$/gmu)].map(match => match[1]!).filter(member => existsSync(resolve(pdf, member, "Cargo.toml")));
  const rows: string[] = [];
  for (const member of members) {
    const manifest = readFileSync(resolve(pdf, member, "Cargo.toml"), "utf8");
    const name = /^name = "([^"]+)"/mu.exec(manifest)?.[1] ?? member;
    const lib = /^\[lib\][^\[]*?^path = "([^"]+)"/mu.exec(manifest)?.[1] ?? "src/lib.rs";
    for (const test of [false, true]) {
      const m = await measure(resolve(pdf, member, lib), test).catch(() => undefined);
      if (m) rows.push(`${(Math.max(m.files / budget.files, m.bytes / budget.bytes) * 100).toFixed(0).padStart(4)}% ${String(m.files).padStart(3)} files ${String(m.bytes).padStart(8)} bytes ${test ? "test" : "lib "} ${name}`);
    }
  }
  console.log(rows.sort().reverse().slice(0, Number(process.argv[3] ?? 25)).join("\n"));
} else {
  const m = await measure(process.argv[2]!, process.argv[3] === "test");
  console.log(m.files, m.bytes, m.lines);
  if (process.argv[4] === "list") for (const [p, e] of [...m.entries].sort((a, b) => b[1].bytes - a[1].bytes)) console.log(e.bytes, e.lines, p.replace(/.*📖️pdf\//u, ""));
}
