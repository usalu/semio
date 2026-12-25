/** 🎯️ Which framework crates compile a Rust file (or manifest) of a patch, per workspace. Usage: touched-crates.ts <root> <patch> */
import { readFileSync, existsSync, statSync } from "node:fs";
import { dirname, join, normalize, relative } from "node:path";

const [root, patch] = process.argv.slice(2) as [string, string];
const isFile = (path: string) => existsSync(path) && statSync(path).isFile();
const touched = new Set(
  readFileSync(patch, "utf8").split("\n")
    .filter((line) => line.startsWith("+++ b/"))
    .map((line) => line.slice(6).split("\t")[0]!)
    .filter((path) => !path.includes("🖨️raster") && /(\.rs|Cargo\.toml)$/.test(path))
    .map((path) => join(root, path)),
);
const unowned = new Set(touched);
for (const workspace of ["🧰️framework/Cargo.toml", "Cargo.toml"]) {
  const base = dirname(join(root, workspace));
  const members: string[] = (Bun.TOML.parse(readFileSync(join(root, workspace), "utf8")) as any).workspace.members;
  const manifests = members.flatMap((member) => member.includes("*") ? [...new Bun.Glob(`${member}/Cargo.toml`).scanSync(base)].map((found) => join(base, found)) : [join(base, member, "Cargo.toml")]);
  for (const manifest of manifests.filter(isFile)) {
    const data = Bun.TOML.parse(readFileSync(manifest, "utf8")) as any;
    if (!data.package) continue;
    const folder = dirname(manifest);
    const queue = [data.lib?.path ?? "src/lib.rs", ...(data.test ?? []).flatMap((test: any) => (test.path ? [test.path] : []))].map((entry: string) => normalize(join(folder, entry)));
    const seen = new Set<string>([manifest]);
    while (queue.length) {
      const path = queue.pop()!;
      if (seen.has(path) || !isFile(path)) continue;
      seen.add(path);
      const text = readFileSync(path, "utf8").replace(/^\s*\/\/.*$/gm, ""), at = dirname(path);
      for (const found of text.matchAll(/#\[path\s*=\s*"([^"]+)"\]|include!\(\s*"([^"]+)"/g)) queue.push(normalize(join(at, found[1] ?? found[2]!)));
    }
    const hits = [...touched].filter((path) => seen.has(path));
    if (!hits.length) continue;
    hits.forEach((path) => unowned.delete(path));
    console.log(`${workspace}\t${data.package.name}\t${hits.length}`);
  }
}
for (const path of unowned) console.log(`unowned\t${relative(root, path)}`);
