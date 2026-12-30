import { readFileSync } from "node:fs";
import { Database } from "bun:sqlite";

const fixture = JSON.parse(readFileSync(process.argv[2], "utf8"));
const db = new Database(":memory:");
try {
  const query = db.query(
    "SELECT (?1 IS NOT ?2) AND ?3 AND NOT (?4 OR ?5 OR ?6) AS selected",
  );
  for (const row of fixture) {
    const result = query.get(row.id, row.issuer, +row.artifact, +row.committed, +row.cancelled, +row.handedOff);
    if (result?.selected !== +row.selected) throw Error(row.name);
  }
  console.log("SQLite agreed on " + fixture.length + " displacement cases.");
} finally {
  db.close();
}
