/** 🪢️ The picker keeps its original path and borrows only the media for archive production. */
import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";
import { dirname, join, basename } from "node:path";
import { fileURLToPath } from "node:url";

test("archive production borrows media from the retained path pair", () => {
  const source = readFileSync(new URL("../🦀️.rs", import.meta.url), "utf8");
  const start = source.indexOf("let Some(ArtifactToolCompletionValue::ArchiveMedia(media, archive, operation))"), end = source.indexOf("fn advance_mounted_genesis_replacement", start);
  const owner = source.slice(start, end);
  expect(owner).toMatch(/let\s*\(port,\s*media\)\s*=\s*media\.as_ref\(\)/);
  expect(owner).toContain("semio_plugin_decl_app::prepares_original_archive_media::<A>(port, media)");
  let framework = dirname(fileURLToPath(import.meta.url));
  while (basename(framework) !== "🧰️framework" && dirname(framework) !== framework) framework = dirname(framework);
  const plugin = join(framework, "🛍️products/💻️os/🔨️modules/🔌️plugin");
  const declaration = readFileSync(join(plugin, "📜️declaration/🧩️app/🎛️artifact-app-trait/🦀️.rs"), "utf8");
  const adapter = readFileSync(join(plugin, "🧵️instance/🔌️plugin-app-impl/🦀️.rs"), "utf8");
  expect(declaration).toMatch(/pub fn prepares_original_archive_media<A:\s*ArtifactApp>[\s\S]*MediaPayload::Intrinsic\s*\{\s*schema,\s*value:\s*semio_framework_value::DslValue::Bytes\(_\)\s*\}[\s\S]*A::original_archive_media_type\(port,\s*schema\)\.is_some_and\(\|expected\|\s*expected\s*==\s*media\.media_type\)/);
  expect(adapter).toContain("semio_plugin_decl_app::prepares_original_archive_media::<A>(port, media)");
  using db = new Database(":memory:");
  const calls = [...owner.matchAll(/(?:begin_original_archive_media\(target,\s*media,|\.advance\(target,\s*media,)/gu)];
  expect(db.query("SELECT json_array_length(?) AS count").get(JSON.stringify(calls.map(row => row[0])))).toEqual({ count: 2 });
  const oracle = db.query("SELECT ?1 = 'spatial:in' AND ?2 = 'spatial.modelspace' AND ?3 = 'bytes' AND ?4 = 'data/value' AS accepted");
  for (const [port, schema, value, type, accepted] of [["spatial:in", "spatial.modelspace", "bytes", "data/value", 1], ["other", "spatial.modelspace", "bytes", "data/value", 0], ["spatial:in", "other", "bytes", "data/value", 0], ["spatial:in", "spatial.modelspace", "text", "data/value", 0], ["spatial:in", "spatial.modelspace", "bytes", "other", 0]] as const) expect(oracle.get(port, schema, value, type)).toEqual({ accepted });
  expect(owner).not.toMatch(/media\.(?:take|clone)\(\)/);
});
