/** 🗃️ Checks the archive parent custody passed to the staging owner. */
import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";

test("archive entry points preserve their parent custody and explicit load intent", () => {
  const source = readFileSync(new URL("../../🧵️instance/🔌️plugin-app-impl/🦀️.rs", import.meta.url), "utf8");
  const db = new Database(":memory:");
  try {
    const expected = db.query("SELECT CASE WHEN ? = 'begin_command_document_archive_load' THEN 'Some(pages)' ELSE 'None' END AS parent, CASE WHEN ? = 'begin_document_archive_merge' THEN 'Merge' ELSE 'Restore' END AS intent");
    for (const name of ["begin_document_archive_load", "begin_command_document_archive_load", "begin_document_archive_merge"]) {
      const body = source.match(new RegExp(`fn ${name}\\([^\\n]*`))?.[0];
      expect(body).toBeDefined();
      const actual = body!.match(/\.begin_document_archive_load\(operation,\s*archive,\s*(None|Some\(pages\)),\s*admission,\s*semio_plugin_document_media::ArchiveLoadIntent::(Merge|Restore),\s*cx\)/);
      expect(actual && { parent: actual[1], intent: actual[2] }).toEqual(expected.get(name, name));
    }
  } finally {
    db.close();
  }
});
