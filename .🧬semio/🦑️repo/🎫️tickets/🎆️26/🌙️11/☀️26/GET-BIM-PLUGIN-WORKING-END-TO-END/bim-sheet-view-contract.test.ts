import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {createHash} from "node:crypto";
import vectors from "./bim-sheet-view-vectors.json" with {type:"json"};

test("sheet default contract and old fallback differ for displayed ceiling",async()=>{
 const p=import.meta.dir+"/🗑️generated/am/01/objects/66c1220d3bba5775ed9fde99bc39243dc8297eb9aa191d8a9538a39a77226990",bytes=await Bun.file(p).arrayBuffer();
 expect(createHash("sha256").update(Buffer.from(bytes)).digest("hex")).toBe("66c1220d3bba5775ed9fde99bc39243dc8297eb9aa191d8a9538a39a77226990");
 const source=new TextDecoder().decode(bytes);expect(source).toContain("default_view(ctx.snapshot, sheet, working_plan_view(ctx.snapshot, ctx.working).as_deref())");
 const sql=new Database(":memory:");try{for(const row of vectors){
  const free=(id:string|null)=>id!==null&&row.views.includes(id)&&!row.used.includes(id);
  const old=row.selected??(free(row.working)?row.working:row.views.find(free)??null);
  expect(old,row.name).toBe(row.old);
  sql.exec("CREATE TABLE views (id TEXT, ordinal INTEGER, used INTEGER)");row.views.forEach((v,i)=>sql.query("INSERT INTO views VALUES (?,?,?)").run(v,i,Number(row.used.includes(v))));
  const result=sql.query("SELECT COALESCE(?1, (SELECT id FROM views WHERE id=COALESCE(?2,?3) AND used=0), (SELECT id FROM views WHERE used=0 ORDER BY ordinal LIMIT 1)) AS chosen").get(row.selected,row.shown,row.working) as {chosen:string|null};
  expect(result.chosen,row.name).toBe(row.expected);sql.exec("DROP TABLE views");
 }}finally{sql.close();}
});
