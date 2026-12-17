import { readFileSync } from "node:fs";
import { Database } from "bun:sqlite";
const path="🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🧪️tests/🖼️wgpu-ui-image-loading/paged-resource.json";
const fixture=JSON.parse(readFileSync(path,"utf8"));
const db=new Database(":memory:");
const actual=db.query(`WITH RECURSIVE pages(page,start) AS (SELECT 1,0 UNION ALL SELECT page+1,start+?2 FROM pages WHERE start+?2<?1) SELECT page,min(?2,?1-start) bytes FROM pages UNION ALL SELECT 0,0`).all(fixture.bytes,fixture.pageBytes);
if(JSON.stringify(actual)!==JSON.stringify(fixture.requests))throw Error(`SQLite pages ${JSON.stringify(actual)} differ from fixture`);
db.close();console.log(JSON.stringify(actual));
