/** ✂️ Turns a private copy of the source cut into the DWG-only product: `repo <this file> <copy> [--check]`. The graph build admits no component substitution, so every plugin the variant's declaration replaces gets the declared source, dependencies and plugin dependencies written over its production component. The declaration and the variant component sources come from the live tree, so a frozen copy needs none of them; the copy's contribution drops `components`, which its graph build does not read. `--check` only reports what would be written. */
import { readFileSync, writeFileSync } from "node:fs";
import { dirname, join, relative, resolve } from "node:path";

const root = resolve(process.argv[2] ?? ""), check = process.argv.includes("--check");
if (!process.argv[2]) throw Error("usage: overlay.ts <copy> [--check]");
const live = import.meta.dir.split("/.🧬semio/")[0]!, own = (path: string) => readFileSync(join(live, path), "utf8");
const variant = "✏️s/🧑‍💻dev/🎭️variants/🖊️stdio-dwg";
const read = (path: string) => readFileSync(join(root, path), "utf8"), write = (path: string, text: string) => { console.log(`${check ? "would write" : "write"} ${path}`); if (!check) writeFileSync(join(root, path), text); };
const { components: declared, ...contribution } = JSON.parse(own(`${variant}/🧬️schema/🔣️.json`));
const manifests = [...new Bun.Glob("**/📦️packages/🦀️rust/Cargo.toml").scanSync({ cwd: join(root, "🌎️hub") })].map((path) => `🌎️hub/${path}`);

for (const [index, plugin] of declared.plugins.entries()) {
  const production = manifests.find((path) => (Bun.TOML.parse(read(path)) as any).package?.name === plugin.productionPackage);
  if (!production) throw Error(`no production component ${plugin.productionPackage}`);
  const alternate = own(plugin.manifest), manifest = read(production), parsed = Bun.TOML.parse(manifest) as any;
  const rows = manifest.slice(0, manifest.indexOf("\n[dependencies]") + 1)
    .replace(/^depends-on = .*\n/m, "")
    .replace(/^(component-kind = .*)$/m, plugin.dependencies.length ? `$1\ndepends-on = ${JSON.stringify(plugin.dependencies)}` : "$1")
    .split(/(?=^\[)/m)
    .filter((block) => !block.startsWith("[[package.metadata.semio.playground]]") || index === 0 && declared.variants.some((name: string) => block.includes(`variant = "${name}"`)));
  const dependencies = alternate.slice(alternate.indexOf("[dependencies]")).replace(/path = "([^"]+)"/g, (_, path: string) => `path = "${relative(join(root, dirname(production)), resolve(root, dirname(plugin.manifest), path)).replaceAll("\\", "/")}"`);
  write(production, rows.join("") + dependencies + "\n");
  write(relative(root, resolve(root, dirname(production), parsed.lib.path)).replaceAll("\\", "/"), own(relative(root, resolve(root, dirname(plugin.manifest), (Bun.TOML.parse(alternate) as any).lib.path))));
}

write(`${variant}/🧬️schema/🔣️.json`, JSON.stringify(contribution, null, 2) + "\n");
const entry = read("✏️s/🧑‍💻dev/🎭️variants/🖨️raster/🚀️entry/🟦️.ts");
const guard = /if \(variant !== "raster"\) throw new Error\("[^"]*"\);/;
if (!guard.test(entry)) throw Error("Generic catalog entry changed");
write(`${variant}/🚀️entry/🟦️.ts`, entry.replace(guard, "if (!/^stdio-dwg-ac10(?:18|24)$/u.test(variant)) throw new Error(\"DWG requires one of its variants\");"));
console.log(`overlay ${check ? "checked" : "applied"}`);
