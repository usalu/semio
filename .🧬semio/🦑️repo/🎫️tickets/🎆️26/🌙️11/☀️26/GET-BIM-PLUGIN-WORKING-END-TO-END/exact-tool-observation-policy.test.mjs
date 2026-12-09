import {test, expect} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";

const fixture=JSON.parse(readFileSync(new URL("./exact-tool-observation-policy.json",import.meta.url),"utf8"));
function policy(row) {
 if(row.cancelled || !row.identity || !row.revision || !row.custody) return "defer";
 if(!row.fresh || row.sample==="failed") return "clear";
 if(row.sample==="unscheduled") return "keep";
 if(row.overlap!=="none") return "clear";
 return "publish";
}
test("exact Tool observation policy agrees with independent SQLite fixture",()=>{
 const db=new Database(":memory:");
 try {
  const oracle=db.query(`SELECT CASE WHEN NOT json_extract(?1, '$.identity') OR NOT json_extract(?1, '$.revision') OR NOT json_extract(?1, '$.custody') OR json_extract(?1, '$.cancelled') THEN 'defer' WHEN NOT json_extract(?1, '$.fresh') OR json_extract(?1, '$.sample') = 'failed' THEN 'clear' WHEN json_extract(?1, '$.sample') = 'unscheduled' THEN 'keep' WHEN json_extract(?1, '$.overlap') != 'none' THEN 'clear' ELSE 'publish' END AS action`);
  for(const row of fixture.cases){expect(policy(row),row.id).toBe(row.expected);expect(oracle.get(JSON.stringify(row)).action,row.id).toBe(row.expected)}
 } finally {db.close()}
});
