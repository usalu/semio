import { readFile } from "node:fs/promises";
import { dirname, resolve } from "node:path";
import { readRustSourceClosureV1, rustSourceCountsV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";

const foundation = ["unix", "target_os=\"macos\"", "target_arch=\"aarch64\"", "target_family=\"unix\"", "target_pointer_width=\"64\""];
const roots = ["✏️s/🔌️plugins/📕️norm/🗿️artifacts/🧱️din4108", "✏️s/🔌️plugins/📕️norm/📇️registry"];
const root = process.cwd();
const paths = Bun.spawnSync(["rg", "--files", "-g", "Cargo.toml", ...roots]);
if (paths.exitCode !== 0) throw Error(paths.stderr.toString());
const source = (file: string) => readFile(file).catch(error => {
  if (error.code === "ENOENT") return null;
  throw error;
});

for (const path of paths.stdout.toString().trim().split("\n")) {
  const document = Bun.TOML.parse(await readFile(path, "utf8")) as {
    package?: { name: string };
    lib?: { path?: string };
    features?: Record<string, string[]>;
  };
  if (!document.package) continue;
  const manifestDirectory = resolve(dirname(path)), entry = resolve(manifestDirectory, document.lib?.path ?? "src/lib.rs");
  if (!(await source(entry))) continue;
  const normalFeatures = Object.keys(document.features ?? {});
  for (const features of [normalFeatures.filter(feature => feature === "default"), normalFeatures]) {
    const cfg = [...foundation, ...features.map(feature => "feature=" + JSON.stringify(feature))];
    try {
      const owned = await readRustSourceClosureV1([entry], root, cfg, source, { manifestDirectory, generated: () => undefined }, undefined, false);
      const measured = rustSourceCountsV1(owned);
      if (measured.files >= 32 || measured.bytes >= 242_000 || measured.lines >= 3700) {
        console.log(JSON.stringify({ package: document.package.name, features, measured, manifest: path }));
      }
    } catch (error) {
      console.log(JSON.stringify({ package: document.package.name, features, staticRefusal: String(error), manifest: path }));
    }
    if (normalFeatures.length === 0) break;
  }
}
