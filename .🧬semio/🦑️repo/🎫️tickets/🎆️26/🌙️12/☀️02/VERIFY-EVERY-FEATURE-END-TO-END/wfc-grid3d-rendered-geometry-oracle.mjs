import assert from "node:assert/strict";
import { Database } from "bun:sqlite";
import { readFile } from "node:fs/promises";
const evidencePath = process.argv[2] ?? new URL("./🗑️generated/wfc-grid3d-325625c0ad-authored-6255/authored-evidence.json", import.meta.url);
const evidence = JSON.parse(await readFile(evidencePath, "utf8"));
const db = new Database(":memory:");
try {
  db.exec("CREATE TABLE axis(axis TEXT, n INTEGER, position REAL, size REAL); INSERT INTO axis VALUES ('x',0,0,1),('x',1,1,2),('x',2,3,2),('x',3,5,1),('y',0,0,3),('y',1,3,1.5),('y',2,4.5,1.5),('z',0,0,1),('z',1,1,1),('z',2,2,1),('z',3,3,2); CREATE TABLE allowed(below TEXT, above TEXT); INSERT INTO allowed VALUES ('air','air'),('floor','air'),('floor','wall'),('roof','air'),('wall','roof'),('wall','wall');");
  const rows = JSON.stringify(evidence.instances);
  const expectedIds = db.query(`SELECT printf('%d:%d:%d', x.n,y.n,z.n) AS id FROM axis x CROSS JOIN axis y CROSS JOIN axis z WHERE x.axis='x' AND y.axis='y' AND z.axis='z' AND NOT(x.n=3 AND y.n=2 AND z.n=3) ORDER BY id`).all().map(row => row.id);
  assert.deepEqual(evidence.instances.map(instance => instance.id).sort(), expectedIds, "Grid 3D cell roster");
  const errors = db.query(`WITH cells AS (SELECT value AS v, json_extract(value,'$.id') AS id, substr(json_extract(value,'$.meshId'),6) AS tile FROM json_each(?1)), expected AS (SELECT printf('%d:%d:%d', x.n,y.n,z.n) AS id, x.position AS px,y.position AS py,z.position AS pz,x.size AS sx,y.size AS sy,z.size AS sz FROM axis x CROSS JOIN axis y CROSS JOIN axis z WHERE x.axis='x' AND y.axis='y' AND z.axis='z' AND NOT(x.n=3 AND y.n=2 AND z.n=3)) SELECT c.id FROM cells c JOIN expected e ON c.id=e.id WHERE json_extract(c.v,'$.position[0]')<>e.px OR json_extract(c.v,'$.position[1]')<>e.py OR json_extract(c.v,'$.position[2]')<>e.pz OR json_extract(c.v,'$.scale[0]')<>e.sx OR json_extract(c.v,'$.scale[1]')<>e.sy OR json_extract(c.v,'$.scale[2]')<>e.sz OR c.tile NOT IN ('air','floor','roof','wall')`).all(rows);
  assert.deepEqual(errors, []);
  const illegal = db.query(`WITH cells AS (SELECT json_extract(value,'$.id') AS id,substr(json_extract(value,'$.meshId'),6) AS tile FROM json_each(?1)), coords AS (SELECT x.n AS x,y.n AS y,z.n AS z,c.tile FROM axis x CROSS JOIN axis y CROSS JOIN axis z JOIN cells c ON c.id=printf('%d:%d:%d',x.n,y.n,z.n) WHERE x.axis='x' AND y.axis='y' AND z.axis='z') SELECT a.x,a.y,a.z,a.tile,b.tile AS above FROM coords a JOIN coords b ON a.x=b.x AND a.z=b.z AND b.y=a.y+1 LEFT JOIN allowed r ON r.below=a.tile AND r.above=b.tile WHERE r.below IS NULL`).all(rows);
  assert.deepEqual(illegal, []);
  assert.equal(evidence.instances.length,47);
  assert.equal(evidence.instances.find(x=>x.id==="0:0:0")?.meshId,"tile:floor");
  console.log("47 rendered cells match nonuniform geometry and all vertical tile rules");
} finally { db.close(); }
