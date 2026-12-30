import { Database } from "bun:sqlite";
import { readFile } from "node:fs/promises";
const data = JSON.parse(await readFile(new URL("./🧫️nested-widget-draft-owner.json", import.meta.url), "utf8"));
if (data.schema !== "semio.proposal.nested-widget-draft-owner/v1") throw Error("fixture schema");
const db = new Database(":memory:");
const query = db.query(`SELECT CASE
 WHEN json_extract(?1,"$.opened.actor") IS NOT json_extract(?1,"$.current.actor")
 OR json_extract(?1,"$.opened.incarnation") IS NOT json_extract(?1,"$.current.incarnation")
 OR json_extract(?1,"$.opened.path") IS NOT json_extract(?1,"$.current.path")
 OR json_extract(?1,"$.opened.region") IS NOT json_extract(?1,"$.current.region") THEN "retire"
 WHEN json_extract(?1,"$.draft") = json_extract(?1,"$.opened.base") OR json_extract(?1,"$.draft") = json_extract(?1,"$.current.value") THEN "no-op"
 WHEN json_extract(?1,"$.opened.base") IS NOT json_extract(?1,"$.current.value") THEN "conflict"
 ELSE "commit" END AS decision`);
for (const row of data.cases) { const result = query.get(JSON.stringify(row)).decision; if (result !== row.expected) throw Error(row.name + ": " + result); }
console.log("SQLite independent decision oracle: " + data.cases.length + " cases passed");
