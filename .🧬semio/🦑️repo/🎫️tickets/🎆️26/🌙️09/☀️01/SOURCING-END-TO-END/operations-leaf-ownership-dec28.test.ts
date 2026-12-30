import { expect, test } from "bun:test";
import { readFileSync, existsSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
const base = new URL("../../../../../../../✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any/", import.meta.url);
const read = (file: string) => readFileSync(new URL(file, base), "utf8");
test("operations uses the real shared mutation owners", () => {
  const manifestPath = "🧬️schema/⚙️operations/📦️packages/🦀️rust/Cargo.toml";
  const manifest = read(manifestPath);
  for (const owner of ["mutations", "mutations-media"]) {
    const found = manifest.match(new RegExp("semio-s-artifact-sourcing-curation-" + owner + "\\s*=\\s*\\{\\s*path\\s*=\\s*\"([^\"]+)\""));
    expect(found).not.toBeNull();
    expect(existsSync(resolve(dirname(fileURLToPath(new URL(manifestPath, base))), found![1], "Cargo.toml"))).toBe(true);
  }
  const mirror = read("🧬️schema/⚙️operations/📦️packages/🦀️rust/🪞️mirror/🦀️.rs");
  for (const owner of ["semio_s_artifact_sourcing_curation_mutations", "semio_s_artifact_sourcing_curation_mutations_media"]) expect(mirror).toContain("pub use " + owner + "::standards::v1::subsets::any::schema::mutations");
  for (const module of ["create_image", "delete_image", "change_image_camera", "change_representation_placement", "create_curated_item", "change_object_value", "create_object"]) expect(mirror).not.toMatch(new RegExp("pub mod " + module + "\\s*\\{"));
  const child = read("🧬️schema/🧬️mutations/📦️packages/🦀️rust/🦀️.rs");
  for (const name of ["ObjectKindExtra", "object_from_extra", "catalog_child_handle_from_extras"]) expect(child).toContain(name);
  for (const old of ["catalog_handle_of_types", "kit_types_of", "🔢change-curated-item-count/"]) expect(child).not.toContain(old);
  expect(child).toContain("🔢change-curated-item/");
});

test("app shares the actual command package types", () => {
  const manifestPath = "🧬️schema/💡️inferences/🧪️tests/🔬️unit/📦️packages/🦀️rust/Cargo.toml";
  const manifest = read(manifestPath);
  const dependency = manifest.match(/semio-s-artifact-sourcing-curation-commands\s*=\s*\{\s*path\s*=\s*"([^"]+)"/);
  expect(dependency).not.toBeNull();
  expect(existsSync(resolve(dirname(fileURLToPath(new URL(manifestPath, base))), dependency![1], "Cargo.toml"))).toBe(true);
  const mirror = read("🧬️schema/💡️inferences/🧪️tests/🔬️unit/📦️packages/🦀️rust/🪞️mirror/🦀️.rs");
  expect(mirror).toContain("semio_s_artifact_sourcing_curation_commands::editor::sourcing::commands");
  for (const module of ["change_image_caption", "attach_file", "import_attachment", "attach_address", "activate_representation", "change_image_camera", "change_representation_placement", "delete_representation", "delete_image", "change_object_value", "change_object_availability", "show_details_section"]) expect(mirror).not.toMatch(new RegExp("pub mod " + module + "\\s*;"));
  const standalone = read("✏️editor/🎮️commands/📦️packages/🦀️rust/🦀️.rs");
  expect(standalone).not.toContain("pub mod translate_selection");
  expect(standalone).toContain("pub mod change_image_camera");
  expect(read("✏️editor/🎮️commands/📦️packages/🦀️rust/Cargo.toml")).toMatch(/\[dev-dependencies\][\s\S]*serde_json\.workspace\s*=\s*true/);
});

test("mounted commands do not depend on dormant transfer", () => {
  const manifest = read("✏️editor/🎮️commands/📦️packages/🦀️rust/Cargo.toml");
  expect(manifest).not.toContain("semio-s-artifact-sourcing-curation-transfer");
  expect(manifest).toContain("semio-framework-dsl-record =");
  expect(manifest).toMatch(/\[dev-dependencies\][\s\S]*serde_json\.workspace\s*=\s*true/);
});
