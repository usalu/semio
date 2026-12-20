import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {formatScriptProcessActivityV1} from "../../🟦️.ts";
import cases from "./release-units.json" with {type:"json"};

test("release compiler progress preserves closed counts",()=>{
 using db=new Database(":memory:");
 for(const row of cases){
  const parts=row.resource.split(":").slice(-3),canonical=parts.every(part=>/^(?:0|[1-9][0-9]*)$/u.test(part));
  const oracle=db.query("select case when ?1=1 and ?2+?3+?4 between 1 and 200000 then 'build · Release compiler units observed by 3 s: '||?2||' restored, '||?3||' compiled, '||?4||' failed' else null end result").get(canonical?1:0,...parts.map(Number)) as {result:string|null};
  expect(oracle.result,row.name).toBe(row.expected);
  expect(formatScriptProcessActivityV1({owner:"tooling-fixture",command:"build",stage:"running",activity:{resource:row.resource,mode:"shared",elapsedMs:3000}},{SEMIO_LANGUAGE:"en"}),row.name).toBe(row.expected);
 }
 const ordinary=formatScriptProcessActivityV1({owner:"tooling-fixture",command:"build",stage:"running",activity:{resource:"source:implementation-closure:16",mode:"shared",elapsedMs:1000}},{SEMIO_LANGUAGE:"en"});
 expect(ordinary).toContain("16 files");
});
