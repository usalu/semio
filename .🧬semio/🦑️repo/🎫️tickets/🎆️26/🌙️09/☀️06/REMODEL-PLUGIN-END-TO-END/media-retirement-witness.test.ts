import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
import { readFileSync } from "node:fs";

const root = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin";
const media = `${root}/🎞️media`;
const laws = JSON.parse(readFileSync(`${media}/🧾️retirement-laws.json`, "utf8"));
const schema = JSON.parse(readFileSync(`${media}/🧾️retirement-laws.schema.json`, "utf8"));

test("segmented custody vectors agree with SQLite", () => {
  expect(new Ajv({ strict: true }).compile(schema)(laws)).toBe(true);
  const db = new Database(":memory:");
  try {
    for (const row of laws.cases) {
      const actual = db.query("SELECT (? IN ('output','handle')) AS sameHandle, (? = 'empty') AS terminal").get(row.phase, row.phase) as { sameHandle: number; terminal: number };
      expect(actual).toEqual({ sameHandle: Number(row.sameHandle), terminal: Number(row.terminal) });
    }
  } finally { db.close(); }
});

test("production closes output before its exact retained handle", () => {
  const source = readFileSync(`${media}/🦀️.rs`, "utf8");
  const owner = source.slice(source.indexOf("pub struct MediaDownloadRetirement"));
  expect(owner).toContain("media_export_handle.take()");
  expect(owner).toContain("plugin_typed_owner_original(&mut self.original,&mut self.active,effect)");
  expect(owner).toContain("plugin_typed_owner_original(&mut self.handle,&mut self.handle_close,effect)");
  expect(owner).toContain("self.original.is_none()&&self.active.is_none()&&self.handle.is_none()&&self.handle_close.is_none()");
  expect(readFileSync(`${root}/🪜️maintenance-ladder/🦀️.rs`, "utf8")).toContain("original.exact_media_handle().is_some_and(|handle|handle.operation_id.0!=operation_id)");
});
