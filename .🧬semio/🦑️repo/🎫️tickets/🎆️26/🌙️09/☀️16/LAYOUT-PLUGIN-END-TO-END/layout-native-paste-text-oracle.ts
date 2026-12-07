/** 📋 Compares the native paste text decision with the browser's real routing. */
import assert from "node:assert/strict";
import { readFileSync, writeFileSync } from "node:fs";
import { spawnSync } from "node:child_process";
import { join } from "node:path";
import { pathToFileURL } from "node:url";

const root = process.cwd();
const paths = {
  source: "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/📄️docs/🧬️component/📋️paste-text.rs",
  browser: "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🪟️window-panes/📋️clipboard-activation/🟦️.ts",
  fixture: "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🧪️tests/🧫️fixtures/📋️clipboard-text-routing.json",
};
const { routePasteFragment } = await import(pathToFileURL(join(root, paths.browser)).href) as {
  routePasteFragment(retained: unknown, system: string): unknown;
};
const rows = JSON.parse(readFileSync(join(root, paths.fixture), "utf8")) as { retained: string; system: string; keep: boolean }[];
const array = (value: string) => "&[" + Array.from(new TextEncoder().encode(value), byte => byte + "u8").join(",") + "] as &[u8]";
const cases = rows.map(row => {
  const retained = { schema: "layout.clipboard.v1", dslText: row.retained, packBytes: [0, 128, 255] };
  assert.equal(routePasteFragment(retained, row.system) === retained, row.keep);
  return "(" + array(row.retained) + "," + array(row.system) + "," + row.keep + ")";
});
const generated = join(import.meta.dir, "🗑️generated");
const source = join(generated, "native-paste-text.rs");
const binary = join(generated, "native-paste-text" + (process.platform === "win32" ? ".exe" : ""));
const code = readFileSync(join(root, paths.source), "utf8").replace("pub(super) fn same_clipboard_text", "fn same_clipboard_text");
writeFileSync(source, code + `
#[test]
fn matches_browser_paste_text() {
  for (retained, system, keep) in [${cases.join(",")}] {
    assert_eq!(same_clipboard_text(std::str::from_utf8(retained).unwrap(), std::str::from_utf8(system).unwrap()), keep);
  }
}
`);
const toolchain = Bun.TOML.parse(readFileSync(join(root, "rust-toolchain.toml"), "utf8")) as { toolchain: { channel: string } };
const built = spawnSync("rustup", ["run", toolchain.toolchain.channel, "rustc", "--edition", "2024", "--test", "--crate-name", "native_paste_text", source, "-o", binary], { stdio: "inherit" });
assert.equal(built.status, 0);
assert.equal(spawnSync(binary, [], { stdio: "inherit" }).status, 0);
console.log("Browser and native text routing matched", rows.length, "shared fixtures");
