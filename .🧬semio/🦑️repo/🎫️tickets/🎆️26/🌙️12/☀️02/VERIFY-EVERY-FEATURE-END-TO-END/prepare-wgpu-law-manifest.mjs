import { readFile, mkdir, writeFile, copyFile } from "node:fs/promises";
import { resolve, dirname } from "node:path";

const root = resolve("C:/semio");
const original = resolve(root, "🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/🧪️tests/🥣️companion/📦️packages/🦀️rust/Cargo.toml");
const out = resolve(root, ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️02/VERIFY-EVERY-FEATURE-END-TO-END/🗑️generated/wgpu-law-detached");
const source = await readFile(original, "utf8");
const framework = await readFile(resolve(root, "🧰️framework/Cargo.toml"), "utf8");
const lints = framework.slice(framework.indexOf("[workspace.lints.rust]"), framework.indexOf("[workspace.dependencies.semio-ui-contract-values]"));
const dependencies = source.split("[dev-dependencies]")[1].replace(/path = "([^"]+)"/g, (_, path) => `path = "${resolve(dirname(original), path).replaceAll("\\", "/")}"`).replace('semio-framework-trace = { workspace = true }', `semio-framework-trace = { path = "${resolve(root, "🧰️framework/🔨️modules/⏱️trace/📦️packages/🦀️rust").replaceAll("\\", "/")}" }`);
const lib = resolve(dirname(original), "../../🦀️.rs").replaceAll("\\", "/");
const manifest = `[package]\nname = "semio-ui-wgpu-laws"\nversion = "0.1.0"\nedition = "2021"\nrust-version = "1.95"\n\n[lints]\nworkspace = true\n\n[lib]\npath = "${lib}"\n\n[workspace]\nresolver = "2"\n\n${lints}\n[dev-dependencies]\n${dependencies}`;
await mkdir(out, { recursive: true });
await writeFile(resolve(out, "Cargo.toml"), manifest);
await copyFile(resolve(root, "🧰️framework/Cargo.lock"), resolve(out, "Cargo.lock"));
console.log(`Prepared ${out}`);
