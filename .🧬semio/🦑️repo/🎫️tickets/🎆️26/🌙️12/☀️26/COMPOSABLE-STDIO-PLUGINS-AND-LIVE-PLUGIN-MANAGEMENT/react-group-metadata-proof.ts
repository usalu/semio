import assert from "node:assert/strict";
import { Database } from "bun:sqlite";
import { mergeDiscoveredGroupEntries } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🚀️plugin-lifecycle/group-entries.ts";
import cases from "./react-group-metadata.cases.json";

const retained = {
  pluginId: "fixture",
  moduleUrl: "/extensions/one/index.js",
  tags: ["video"],
  dependencies: [{ pluginId: "base", version: "=1.0.0" }],
};
const db = new Database(":memory:");
try {
  const project = db.query(`
    select coalesce(json_extract(?1, '$.tags'), case when ?2 = ?3 then json_extract(?4, '$.tags') end) as tags,
           coalesce(json_extract(?1, '$.dependencies'), case when ?2 = ?3 then json_extract(?4, '$.dependencies') end) as dependencies
  `);
  for (const row of cases) {
    const [entry] = mergeDiscoveredGroupEntries([retained], [{ pluginId: retained.pluginId, moduleUrl: row.moduleUrl, ...row.discovered }]);
    assert.deepEqual(entry?.tags ?? null, row.tags);
    assert.deepEqual(entry?.dependencies ?? null, row.dependencies);
    assert.deepEqual(project.get(JSON.stringify(row.discovered), row.moduleUrl, retained.moduleUrl, JSON.stringify(retained)), {
      tags: row.tags === null ? null : JSON.stringify(row.tags),
      dependencies: row.dependencies === null ? null : JSON.stringify(row.dependencies),
    });
  }
} finally {
  db.close();
}
console.log("Passed four exact group metadata cases against SQLite");
