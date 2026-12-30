/** 🧪️ Laws of who judged a merged text, from language-neutral cases; an independent reading of the same cases with minimatch agrees. @see ./🔣️.json */
import {expect,test} from "bun:test";
import {minimatch} from "minimatch";
import cases from "./🔣️.json" with {type:"json"};
import {landHasJudgeV1,landJudgedV1,landJudgesV1,landMergedLinesV1} from "../🟦️.ts";
import type {LandSnapshotV1} from "../../🔁️recheck/🟦️.ts";

const snapshotOf=(row:(typeof cases.cases)[number])=>row.inputs===null?undefined:{inputs:row.inputs,rows:row.rows.map(gate=>({seconds:0,detail:[],...gate}))} as unknown as Pick<LandSnapshotV1,"inputs"|"rows">;

for(const row of cases.cases)test(row.name,()=>{
 expect(landJudgesV1(row.path,snapshotOf(row))).toEqual(row.judged);
 const inputs=(row.inputs??{}) as Record<string,readonly string[]>,ran=(id:string)=>row.rows.find(gate=>gate.id===id&&gate.status==="passed") as {green?:string[]}|undefined;
 expect({types:/\.[cm]?[jt]sx?$/u.test(row.path)&&ran("typecheck")!==undefined&&(inputs.typecheck??[]).some(input=>input===row.path),rust:row.path.endsWith(".rs")&&ran("rust")!==undefined&&(inputs.rust??[]).some(input=>input.length>2&&minimatch(row.path,input)),tests:(ran("tests")?.green??[]).filter(file=>(inputs["test:"+file]??[]).some(input=>input===row.path))}).toEqual(row.judged);
});

test("what nothing judged stands first and names --hold, in both languages; long test lists are shortened with their count",()=>{
 const tests=["a","b","c","d"].map(name=>`lib/🧪️tests/${name}.ts`),snapshot={inputs:Object.fromEntries(tests.map(file=>["test:"+file,["lib/a.ts"]])),rows:[{id:"tests",status:"passed",seconds:0,detail:[],green:tests}]} as unknown as LandSnapshotV1;
 const merged=landJudgedV1([{path:"lib/a.ts",at:"2026-12-28T00:00:00.000Z",from:"peer"},{path:"lib/x.json",at:"2026-12-28T00:00:00.000Z",from:null}],snapshot);
 expect(merged.map(row=>[row.path,landHasJudgeV1(row.judged)])).toEqual([["lib/x.json",false],["lib/a.ts",true]]);
 for(const language of ["en","de"] as const){
  const [first,second]=landMergedLinesV1(merged,language);
  expect(first).toContain("--hold");expect(first).toContain("lib/x.json");
  expect(second).toContain("4 ");expect(second).toContain(tests[2]!);expect(second).not.toContain(tests[3]!);
 }
});
