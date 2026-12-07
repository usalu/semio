/** 🛂️ Checks Layout Editor syntax under the owning Cargo edition and pinned toolchain. */
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { dirname, isAbsolute, relative, resolve } from "node:path";

const [rootArg, ...requestedFiles] = process.argv.slice(2);
assert.ok(rootArg, "Pass a live or sealed repository root");
const root = resolve(rootArg);
const editor = "✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor";
const manifestPath = resolve(root, editor, "📦️packages/🦀️rust/Cargo.toml");
const manifest = Bun.TOML.parse(await Bun.file(manifestPath).text());
const declared = manifest.package.edition;
const workspace = resolve(dirname(manifestPath), manifest.package.workspace, "Cargo.toml");
const edition = typeof declared === "string" ? declared
  : Bun.TOML.parse(await Bun.file(workspace).text()).workspace.package.edition;
const toolchain = Bun.TOML.parse(await Bun.file(resolve(root, "rust-toolchain.toml")).text()).toolchain.channel;
assert.ok(typeof edition === "string" && /^20(?:15|18|21|24)$/.test(edition), "Missing Editor Cargo edition");
assert.ok(typeof toolchain === "string" && toolchain.length, "Missing Rust toolchain");
const files = requestedFiles.length ? requestedFiles : [
  "🕹️layout-play-app/🦀️.rs",
  "🧱️create-layout-app/🦀️.rs",
  "📋️ui-values-and-context-menus/🦀️.rs",
  "🧵️retained-command-factories/🦀️.rs",
];
const editorRoot = resolve(root, editor);
const sources = files.map(file => {
  const resolved = resolve(editorRoot, file);
  const local = relative(editorRoot, resolved);
  assert.ok(local && !local.startsWith("..") && !isAbsolute(local) && file.endsWith(".rs"), "Expected an Editor-owned Rust source");
  return resolved;
});
const repo = process.env.SEMIO_LAYOUT_REPO ?? "repo";
const result = spawnSync(repo, [
  "tools", "exec", "--light", "rustup", "--", "run", toolchain, "rustfmt",
  "--edition", edition, "--config", "skip_children=true", "--emit", "stdout", ...sources,
], { stdio: ["ignore", "ignore", "inherit"] });
if (result.error) throw result.error;
if (result.status !== 0) process.exit(result.status ?? 1);
console.log(`Parsed ${sources.length} Layout Editor sources using Rust ${edition} and ${toolchain}`);
