import {expect, test} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import vectors from "./bim-sheet-preview-starvation.vectors.json" with {type:"json"};
import schema from "./bim-sheet-preview-starvation.schema.json" with {type:"json"};

test("a bounded prefix cannot distinguish the later visible wall",()=>{
  expect(new Ajv().validate(schema,vectors)).toBe(true);
  using db=new Database(":memory:");
  db.run("create table paths (scenario text, idx integer, x0 real, y0 real, x1 real, y1 real)");
  const insert=db.prepare("insert into paths values (?, ?, ?, ?, ?, ?)");
  for(const row of vectors.cases){
    const items=[...Array.from({length:vectors.sharedPrefix.count},()=>vectors.sharedPrefix),row.last];
    items.forEach((v,i)=>insert.run(row.id,i,...v.start,...v.end));
    const found=db.query("select idx from paths where scenario = ? and max(x0,x1) >= ? and min(x0,x1) <= ? and max(y0,y1) >= ? and min(y0,y1) <= ? order by idx").all(row.id,vectors.frame.min[0],vectors.frame.max[0],vectors.frame.min[1],vectors.frame.max[1]) as {idx:number}[];
    expect(found.map(v=>v.idx)).toEqual(row.expected);
    expect(found.filter(v=>v.idx<vectors.pathLimit)).toEqual([]);
  }
  const differing=db.query("select count(*) as n from paths a join paths b on a.idx=b.idx where a.scenario=? and b.scenario=? and a.idx < ? and (a.x0 != b.x0 or a.y0 != b.y0 or a.x1 != b.x1 or a.y1 != b.y1)").get(vectors.cases[0]!.id,vectors.cases[1]!.id,vectors.pathLimit) as {n:number};
  expect(differing.n).toBe(0);
});
