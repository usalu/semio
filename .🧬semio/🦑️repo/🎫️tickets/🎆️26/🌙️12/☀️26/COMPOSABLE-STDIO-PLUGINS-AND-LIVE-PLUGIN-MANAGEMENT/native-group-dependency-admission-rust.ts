import assert from "node:assert/strict";
import { mkdir } from "node:fs/promises";
import { resolve } from "node:path";
import { fileURLToPath } from "node:url";
import Parser from "web-tree-sitter";

type Edges = [string, string[]][];
type Case = { name: string; selected: string[]; available: Edges; resident: Edges; versionInvalid: string[]; failed: string[]; admitted: string[] };
const workspace = fileURLToPath(new URL("../../../../../../../", import.meta.url));
const cases = await Bun.file(resolve(workspace, "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🔀️actions/🎬️shell-actions/🎯️dispatch-action/🧩️plugins-chat/🧪️native-deps.json")).json() as Case[];
await Parser.init();
const parser = new Parser();
parser.setLanguage(await Parser.Language.load(resolve(workspace, "node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm")));
async function definitions(path: string, names: readonly string[]): Promise<string> {
  const tree = parser.parse(await Bun.file(resolve(workspace, path)).text());
  assert(tree && !tree.rootNode.hasError(), path);
  try {
    return names.map(name => {
      const row = tree.rootNode.namedChildren.find(node => node.type === "function_item" && node.childForFieldName("name")?.text === name);
      assert(row, name);
      return row.text;
    }).join("\n");
  } finally { tree.delete(); }
}
const [admission, partition] = await Promise.all([
  definitions("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🔀️actions/🎬️shell-actions/🎯️dispatch-action/🧩️plugins-chat/🦀️.rs", ["native_group_dependency_failures", "native_group_safe_ids", "order_plugin_group"]),
  definitions("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🧲️shell-plugins/⏳️reload-deferral/🦀️.rs", ["partition_plugin_reload", "reachable"]),
]);
parser.delete();
const text = (value: string) => JSON.stringify(value);
const strings = (values: readonly string[]) => "vec![" + values.map(value => text(value) + ".to_owned()").join(",") + "]";
const edges = (values: Edges) => "vec![" + values.map(([id, depends]) => "(" + text(id) + ".to_owned()," + strings(depends) + ")").join(",") + "]";
const assertCases = cases.map(row => `
{
    let selected = ${strings(row.selected)};
    let available: Vec<(String, Vec<String>)> = ${edges(row.available)};
    let version_invalid: Vec<String> = ${strings(row.versionInvalid)};
    let failed = native_group_dependency_failures(&selected, |root| {
        let closure = order_plugin_group(root, &available)?;
        if closure.iter().any(|id| version_invalid.contains(id)) { return Err("unavailable dependency version".into()); }
        Ok(closure)
    });
    let mut edges = available;
    edges.extend(${edges(row.resident)} as Vec<(String, Vec<String>)>);
    assert_eq!(failed, ${strings(row.failed)} as Vec<String>, ${text(row.name)});
    assert_eq!(native_group_safe_ids(&selected, &failed, &edges), ${strings(row.admitted)} as Vec<String>, ${text(row.name)});
}
`).join("\n");
const generated = fileURLToPath(new URL("🗑️generated/", import.meta.url));
await mkdir(generated, { recursive: true });
const rust = resolve(generated, "native-group-dependency-probe.rs");
const binary = resolve(generated, "native-group-dependency-probe" + (process.platform === "win32" ? ".exe" : ""));
await Bun.write(rust, `
mod semio_renderer_wgpu_shell_plugins {
    use std::collections::{BTreeMap, BTreeSet};
    ${partition}
}
${admission}
fn main() {
    ${assertCases}
    println!("Actual native helpers matched ${cases.length} dependency-admission cases");
}
`);
const channel = (Bun.TOML.parse(await Bun.file(resolve(workspace, "rust-toolchain.toml")).text()) as { toolchain: { channel: string } }).toolchain.channel;
const compile = Bun.spawn(["repo", "tools", "exec", "--light", "rustup", "--", "run", channel, "rustc", "--edition=2024", "--crate-name", "native_group_dependency_probe", rust, "-o", binary], {
  cwd: workspace, stdout: "inherit", stderr: "inherit",
});
assert.equal(await compile.exited, 0, "native helper compilation failed");
const test = Bun.spawn([binary], { cwd: workspace, stdout: "inherit", stderr: "inherit" });
assert.equal(await test.exited, 0, "native helper cases failed");
