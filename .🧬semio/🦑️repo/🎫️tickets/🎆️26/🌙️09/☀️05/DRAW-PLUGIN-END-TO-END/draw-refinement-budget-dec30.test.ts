import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {readFile} from "node:fs/promises";

test("refinement fixture maintains absolute and independent incremental limits",async()=>{
 const path="✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🎬️scene/📋️prepare/🧪️tests/🔣️refinement.json";
 const rows=JSON.parse(await readFile(path,"utf8"));using db=new Database(":memory:");
 const query=db.query("select (4 <= ?1 and (case when ?2 = 'same' then 0 else 4 end) <= ?3) as admitted");
 for(const row of rows){const result=query.get(row.absolute,row.mode,row.additional) as {admitted:number};expect(Boolean(result.admitted)).toBe(row.passes);}
});
