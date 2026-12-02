/** 🧪️ Tests the original committer Source module independently of its enclosing Hub binary. */
import { mkdir } from "node:fs/promises";
import { join, resolve } from "node:path";

const workspace = resolve(import.meta.dir, "../../../../../../..");
const generated = join(import.meta.dir, "🗑️generated", "native-source-laws");
const framework = "🧰️framework/🔨️modules";
const dependencies = {
  "semio-framework-job": "🧵️job/📦️packages/🦀️rust",
  "semio-framework-job-headless": "🧵️job/🏃️headless/📦️packages/🦀️rust",
  "semio-framework-job-native-decode": "🧵️job/⏱️context/🛬️decode/📦️packages/🦀️rust",
  "semio-framework-pack-json": "🎒️pack/🔤️json/📦️packages/🦀️rust",
  "semio-framework-value": "🌱️value/📦️packages/🦀️rust",
};
const manifest = [
  '[package]', 'name = "sourcing-native-source-laws"', 'version = "0.1.0"',
  'edition = "2024"', 'publish = false', '', '[workspace]', '', '[lib]',
  'path = "law.rs"', '', '[dependencies]',
  ...Object.entries(dependencies).map(([name, path]) =>
    `${name} = { path = ${JSON.stringify(join(workspace, framework, path))} }`),
  '', '[dev-dependencies]', 'serde_json = "=1.0.149"', '',
].join("\n");
const subject = join(workspace, "🌎️hub/💡️inference/🏃️runtime/🎟️durable-source/🦀️.rs");
const law = [
  'extern crate self as directory;',
  'pub mod __value { pub use semio_framework_value::*; }',
  'pub mod __pack_json { pub use semio_framework_pack_json::*; }',
  '#[cfg(test)]',
  `#[path = ${JSON.stringify(subject)}]`,
  'mod durable_source;',
  '',
].join("\n");
await mkdir(generated, { recursive: true });
await Promise.all([
  Bun.write(join(generated, "Cargo.toml"), manifest),
  Bun.write(join(generated, "law.rs"), law),
]);
