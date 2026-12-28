import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {mergeSweptArgs} from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧬️contract/🧹️row-action-sweep/🟦️.ts";
import fixture from "./row-action-sweep.json" with {type:"json"};

test("row sweeps preserve first-seen IDs and refuse inconsistent scalars",()=>{
 const db=new Database(":memory:");
 try{
  const rows=db.query("select value from json_each(?1) group by value order by min(cast(key as integer))").all(JSON.stringify(fixture.rows.flatMap(row=>row.ids))) as {value:string}[];
  expect(rows.map(row=>row.value)).toEqual(fixture.expected.ids);
  expect(mergeSweptArgs(fixture.rows)).toEqual(fixture.expected);
  expect(mergeSweptArgs(fixture.conflict)).toBeNull();expect(mergeSweptArgs([])).toBeNull();
 }finally{db.close()}
});
