import {test, expect} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv2020 from "ajv/dist/2020.js";
import schema from "../../../../../../../🧰️framework/🔨️modules/📁️filesystem/🏷️file-claims/🧪️tests/🧫️fixtures/window.schema.json" with {type:"json"};
import cases from "../../../../../../../🧰️framework/🔨️modules/📁️filesystem/🏷️file-claims/🧪️tests/🧫️fixtures/window.json" with {type:"json"};

test("canonical claim windows are bounded before bodies are read", () => {
 expect(new Ajv2020().compile(schema)(cases)).toBe(true);
 const db = new Database(":memory:");
 try {
  db.run("create table event(name text, kind text)");
  const query = db.query(`with parsed as (
    select name,kind,substr(name,1,instr(name,'-')-1) as stamp from event
    where name like '%.json' and substr(name,1,1) != '.'
  ), admitted as (
    select * from parsed where length(stamp)>=13 and stamp not glob '*[^0-9]*'
      and (length(stamp)=13 or substr(stamp,1,1)!='0')
      and length(name)>=length(stamp)+16
  ), ranked as (
    select *,row_number() over(order by cast(stamp as integer) desc,substr(name,-13,8) desc,name) as rank from admitted
  ) select name,kind,rank from ranked order by rank`);
  for(const row of cases) {
   db.run("delete from event");
   const insert = db.query("insert into event values(?,?)");
   for(const file of row.files) insert.run(file.name,file.kind);
   const ranked = query.all() as {name:string;kind:string;rank:number}[];
   const selected = ranked.slice(0,row.maximum);
   const ids = selected.filter(file=>file.kind==="claim"||file.kind==="release").map(file=>file.name.slice(-13,-5));
   const visible = row.files.filter(file=>file.name.endsWith(".json")&&!file.name.startsWith("."));
   const damaged = visible.length-ranked.length+selected.filter(file=>!["claim","release"].includes(file.kind)).length;
   expect({ids,damaged,truncated:Math.max(0,ranked.length-row.maximum)}).toEqual(row.expected);
  }
 } finally {db.close()}
});
