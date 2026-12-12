import { readFileSync } from "node:fs";
import assert from "node:assert/strict";
import { Database } from "bun:sqlite";
import { decide } from "./cargo-volume-reservation-model.mjs";

const { cases } = JSON.parse(readFileSync(new URL("./cargo-volume-reservation-vectors.json", import.meta.url), "utf8"));
for (const row of cases) {
  const db = new Database(":memory:");
  db.exec("CREATE TABLE volume(id TEXT PRIMARY KEY, free INTEGER, floor INTEGER); CREATE TABLE held(volume TEXT, bytes INTEGER);");
  for (const [id, v] of Object.entries(row.volumes)) db.query("INSERT INTO volume VALUES(?,?,?)").run(id, v.free, v.floor);
  const admit = db.transaction((needs) => {
    const allowed = db.query("SELECT COUNT(*) AS n FROM json_each(?) j LEFT JOIN volume v ON v.id=j.key WHERE v.free IS NULL OR v.free-v.floor-COALESCE((SELECT SUM(bytes) FROM held WHERE volume=j.key),0)<j.value").get(JSON.stringify(needs)).n === 0;
    if (allowed) for (const [volume, bytes] of Object.entries(needs)) db.query("INSERT INTO held VALUES(?,?)").run(volume, bytes);
    return allowed;
  });
  const result = row.requests.filter(request => admit(request.needs)).map(request => request.id);
  assert.deepEqual(result, row.accepted, row.name);
  assert.deepEqual(decide(row.volumes, row.requests), result, row.name);
  db.close();
}
console.log(`${cases.length} reservation vectors matched SQLite`);
