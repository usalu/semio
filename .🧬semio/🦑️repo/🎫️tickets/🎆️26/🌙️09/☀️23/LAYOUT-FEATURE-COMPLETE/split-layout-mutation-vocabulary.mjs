/** 📚️ Separates the Layout mutation wire vocabulary while keeping its source descriptor in place. */
import assert from "node:assert/strict";
import { readFileSync, existsSync } from "node:fs";
import { join, posix } from "node:path";
const layout = "✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout";
const taxonomy = "🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations";
const packages = "📦️packages/🦀️rust";
const root = join(layout, taxonomy);
const name = "semio-s-artifact-layout-layout-mutations-vocabulary";
const workspacePath = join(layout, "Cargo.toml");
const sourcePath = join(root, "🦀️.rs");
const runtimePath = join(root, packages, "Cargo.toml");
const runtimeSource = join(root, packages, "🦀️.rs");
const vocabularyPath = join(root, "📚️vocabulary", packages, "Cargo.toml");
const vocabularyMember = posix.join(taxonomy, "📚️vocabulary", packages);
const workspace = readFileSync(workspacePath, "utf8");
const source = readFileSync(sourcePath, "utf8");
const runtime = readFileSync(runtimePath, "utf8");
const mount = '#[path="🧳️retained/🦀️.rs"]\npub mod retained;';
assert.equal(source.split(mount).length, 2);
assert.ok(!workspace.includes(name) && !runtime.includes(name));
assert.ok(!existsSync(runtimeSource) && !existsSync(vocabularyPath));
const manifestRow = key => {
  const match = runtime.match(new RegExp("^" + key + " = .*", "mu"));
  assert.ok(match, key);
  return match[0].replace('path = "../', 'path = "../../');
};
const vocabularyDependencies = [
  "semio-framework-diagnostic", "semio-framework-pack-json", "semio-framework-schema",
  "semio-framework-schema-state", "semio-framework-value", "semio-framework-value-derive",
  "semio-os-kernel", "semio-s-artifact-layout-layout-diff", "semio-s-artifact-layout-layout-model",
  "semio-s-artifact-layout-layout-mutations-content", "semio-s-artifact-layout-layout-mutations-decisions",
  "semio-s-artifact-layout-layout-mutations-fields", "semio-s-artifact-layout-layout-mutations-frames",
  "semio-ui-locale", "serde",
].map(manifestRow).join("\n");
const vocabularyTestDependencies = [
  manifestRow("semio-os-command"), manifestRow("semio-os-store-one-item"),
  'semio-os-kernel = { workspace = true, features = ["mutation-testing", "protocol-laws"] }',
  'semio-s-artifact-layout-layout-diff = { workspace = true, features = ["testkit"] }',
  'semio-s-artifact-layout-layout-model = { workspace = true, features = ["testkit"] }',
  'semio-s-artifact-layout-layout-mutations-content = { workspace = true, features = ["testkit"] }',
  'semio-s-artifact-layout-layout-mutations-frames = { workspace = true, features = ["testkit"] }',
].join("\n");
const vocabulary = [
  "[package]",
  'workspace = "../../../../../../../../.."',
  'name = "' + name + '"',
  "version.workspace = true",
  "edition.workspace = true",
  "rust-version.workspace = true",
  'description = "Persisted Layout mutation vocabulary and codecs"',
  "", "[package.metadata.semio]", 'role = "library"',
  "", "[lints]", "workspace = true",
  "", "[lib]", 'path = "../../../🦀️.rs"',
  "", "[features]", runtime.match(/^testkit = .*/mu)[0],
  "", "[dependencies]", vocabularyDependencies,
  "", "[dev-dependencies]", vocabularyTestDependencies, "",
].join("\n");
const content = [
  "change_data_fields", "create_character_style", "create_link", "create_page", "create_paragraph_style",
  "create_parent_page", "create_spread", "create_story", "delete_character_style", "delete_link", "delete_page",
  "delete_paragraph_style", "delete_parent_page", "delete_spread", "delete_story", "rename_layout", "replace_document",
  "set_page_background_drawing", "set_page_guides", "set_page_spread", "set_parent_page_content", "set_story_runs",
  "update_character_style", "update_spread",
];
const frames = [
  "create_frame", "create_layer", "delete_frame", "delete_layer", "drag_frames", "group_frames", "move_frame",
  "rename_group", "resize_frame", "rotate_frame", "set_page_groups", "ungroup_frames", "update_layer",
];
const facade = [
  "//! 🧳️ Retained Layout mutation preparation, publication and inversion.",
  "",
  "#![allow(clippy::result_large_err)]",
  "",
  "extern crate semio_os_kernel as protocol;",
  "",
  "use semio_s_artifact_layout_layout_mutations_content::{",
  ...content.map(name => "    " + name + ","),
  "};",
  "use semio_s_artifact_layout_layout_mutations_frames::{",
  ...frames.map(name => "    " + name + ","),
  "};",
  "pub use semio_s_artifact_layout_layout_mutations_vocabulary::{binary, text, LayoutMutation, KINDS};",
  "",
  '#[path = "../../🧳️retained/🦀️.rs"]',
  "pub mod retained;",
  "",
].join("\n");
const originalMember = '    "' + posix.join(taxonomy, packages) + '",\n';
const workspaceDependency = '[workspace.dependencies.semio-s-artifact-layout-layout-mutations]\npath = "' + posix.join(taxonomy, packages) + '"\n';
assert.ok(workspace.includes(originalMember) && workspace.includes(workspaceDependency));
const updatedWorkspace = workspace
  .replace(originalMember, originalMember + '    "' + vocabularyMember + '",\n')
  .replace(workspaceDependency, workspaceDependency + '\n[workspace.dependencies.' + name + ']\npath = "' + vocabularyMember + '"\n');
const updatedRuntime = runtime
  .replace('path = "../../🦀️.rs"', 'path = "🦀️.rs"')
  .replace('testkit = [', 'testkit = ["' + name + '/testkit", ')
  .replace('[dependencies]\n', '[dependencies]\n' + name + ' = { workspace = true }\n');
const updatedSource = source.replace(/\n{3,}#\[path="🧳️retained\/🦀️\.rs"\]\npub mod retained;\n{2,}/u, "\n\n");
assert.notEqual(updatedSource, source);
const files = [
  [vocabularyPath, vocabulary],
  [runtimeSource, facade],
  [sourcePath, updatedSource],
  [runtimePath, updatedRuntime],
  [workspacePath, updatedWorkspace],
];
for (const [path, body] of files) {
  assert.ok(Buffer.byteLength(path) <= 256, path);
  console.log(path);
}
