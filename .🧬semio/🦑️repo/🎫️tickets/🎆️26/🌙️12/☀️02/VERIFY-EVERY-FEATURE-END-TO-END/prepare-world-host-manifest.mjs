import { readFile, mkdir, writeFile, copyFile } from "node:fs/promises";
import { resolve, dirname } from "node:path";

const root = resolve("C:/semio");
const original = resolve(root, "🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🎛️host/📦️packages/🦀️rust/Cargo.toml");
const out = resolve(root, ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️02/VERIFY-EVERY-FEATURE-END-TO-END/🗑️generated/world-host-detached");
const framework = await readFile(resolve(root, "🧰️framework/Cargo.toml"), "utf8");
let manifest = await readFile(original, "utf8");
manifest = manifest.replace(/^workspace = .*\n/m, "").replace("rust-version.workspace = true", 'rust-version = "1.95"');
manifest = manifest.replace(/path = "([^"]+)"/g, (_, path) => `path = "${resolve(dirname(original), path).replaceAll("\\", "/")}"`);
for (const name of ["semio-framework-job", "semio-framework-tool-run", "semio-framework-async", "semio-framework-hash"]) {
  const section = framework.split(`[workspace.dependencies.${name}]`)[1]?.split("[workspace.")[0];
  const path = section?.match(/path = "([^"]+)"/)?.[1];
  if (!path) throw new Error(`missing workspace dependency ${name}`);
  manifest = manifest.replace(new RegExp(`(${name} = \\{ )workspace = true`, "g"), `$1path = "${resolve(root, "🧰️framework", path).replaceAll("\\", "/")}"`);
}
const lints = framework.slice(framework.indexOf("[workspace.lints.rust]"), framework.indexOf("[workspace.dependencies.semio-ui-contract-values]"));
manifest += `\n[workspace]\nresolver = "2"\n\n${lints}`;
await mkdir(out, { recursive: true });
await writeFile(resolve(out, "Cargo.toml"), manifest);
await copyFile(resolve(root, "Cargo.lock"), resolve(out, "Cargo.lock"));
console.log(`Prepared ${out}`);
