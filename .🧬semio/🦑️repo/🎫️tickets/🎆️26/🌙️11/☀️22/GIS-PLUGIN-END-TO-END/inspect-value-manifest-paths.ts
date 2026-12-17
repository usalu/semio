import { readdirSync, readFileSync, existsSync } from "node:fs";
import { join, resolve, dirname } from "node:path";
const root = resolve("🧰️framework/🔨️modules/🌱️value");
const scan = (directory: string) => {
  for (const entry of readdirSync(directory, { withFileTypes: true })) {
    const path = join(directory, entry.name);
    if (entry.isDirectory()) scan(path);
    else if (entry.isFile() && entry.name === "Cargo.toml") {
      const value = Bun.TOML.parse(readFileSync(path, "utf8")) as any;
      for (const section of [value.dependencies, value["dev-dependencies"], value["build-dependencies"]]) for (const [name, dependency] of Object.entries(section ?? {})) {
        const relative = (dependency as any)?.path;
        if (typeof relative === "string" && !existsSync(join(dirname(path), relative, "Cargo.toml"))) console.log(JSON.stringify({ manifest: path, name, relative, target: resolve(dirname(path), relative) }));
      }
    }
  }
};
scan(root);
