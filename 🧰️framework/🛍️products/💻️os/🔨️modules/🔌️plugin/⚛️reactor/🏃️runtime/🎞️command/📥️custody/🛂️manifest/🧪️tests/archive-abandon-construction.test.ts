/** 🪢️ Preserves the lookup failure and funds the retained archive recovery owner. */
import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";

test("fallible lookup precedes an infallible funded archive constructor", () => {
  const owner = readFileSync(new URL("../🦀️.rs", import.meta.url), "utf8");
  const exchange = readFileSync(new URL("../../../../🔄️exchange/🔀️plugin-exchange/🦀️.rs", import.meta.url), "utf8");
  const method = owner.slice(owner.indexOf("pub fn admit_archive_abandon"), owner.indexOf("pub fn arm_archive_abandon"));
  expect(method).toContain("F:FnOnce()->Box<dyn semio_plugin_reactor_app::OriginalArchiveAbandon>");
  expect(method).toContain("||Ok((make(),RetainedCloneProgress");
  expect(exchange).toMatch(/archive_handoff_demand\(\)\.is_none\(\)[\s\S]*instances\.try_borrow\(\)[\s\S]*instances\.get\(instance_id\)[\s\S]*admit_archive_abandon\([\s\S]*\|\|\s*Box::new\(ArchiveAbandon\s*\{\s*cell:\s*cell\.clone\(\)/);
  using db = new Database(":memory:");
  expect(db.query("SELECT CASE WHEN ? THEN 0 WHEN ? THEN 1 ELSE 0 END AS clones").get(1, 1)).toEqual({ clones: 0 });
  expect(db.query("SELECT CASE WHEN ? THEN 0 WHEN ? THEN 1 ELSE 0 END AS clones").get(0, 1)).toEqual({ clones: 1 });
});
