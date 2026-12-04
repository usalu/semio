/** 🧾 Measures manifest library source closures using the production Rust admission walker. */
import { readFile } from "node:fs/promises";
import { dirname, relative, resolve } from "node:path";
import { readRustSourceClosureV1 } from "@semio-tech/process/artifacts/native-build/source";

const [rootArgument, cfgArgument, ...manifests] = process.argv.slice(2);
if (!rootArgument || !cfgArgument || manifests.length === 0) throw new Error("Supply a source root, comma-separated cfg, and manifest paths");
const root = resolve(rootArgument);
const cfg = cfgArgument.split(",");
for (const path of manifests) {
  const manifest = resolve(root, path);
  const directory = dirname(manifest);
  const parsed = Bun.TOML.parse(await Bun.file(manifest).text()) as {package: {name: string}; lib?: {path?: string}};
  const observed = new Map<string, number>();
  await readRustSourceClosureV1([resolve(directory, parsed.lib?.path ?? "src/lib.rs")], root, cfg, async source => {
    try {
      const bytes = await readFile(source);
      observed.set(relative(root, source), bytes.byteLength);
      return bytes;
    } catch (error) {
      if ((error as NodeJS.ErrnoException).code === "ENOENT") return null;
      throw error;
    }
  }, {manifestDirectory: directory, generated: () => undefined});
  const rows = [...observed].map(([source, bytes]) => ({source, bytes}));
  const bytes = rows.reduce((total, row) => total + row.bytes, 0);
  console.log(JSON.stringify({package: parsed.package.name, cfg, files: rows.length, bytes, rows}));
}
