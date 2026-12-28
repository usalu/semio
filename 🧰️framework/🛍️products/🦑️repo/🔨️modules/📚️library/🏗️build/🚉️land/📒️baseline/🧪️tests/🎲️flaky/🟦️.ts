/** 🎲️ Contract: a test file that is red on the stage and whose failing tests are green on the live tree runs once more, alone; red again it refuses the landing, green it is unsteady, named in a report and recorded in the ledger of the live reds. A landing repeats at most the declared number of files and no file twice, and a file that was unsteady too often counts as red.
 * @see ../../🧬️schema/🔣️.json */
import Ajv from "ajv";
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdtempSync,readFileSync,realpathSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {testPythonV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {LAND_BASELINE_POLICY_V1,landBaselineLedgerPathV1,landBaselineRepeatGreenV1,landBaselineRepeatPlanV1,landBaselineSplitV1,landBaselineUnsteadyListV1,landBaselineUnsteadyV1,type LandBaselinePortV1,type LandBaselineRepeatV1} from "../../🟦️.ts";
import schema from "../../🧬️schema/🔣️.json";
import fixture from "./🔣️.json";

const FILE="lib/🧪️tests/🟦️.ts",NAME="a racy one",failure={file:FILE,names:[NAME],detail:"error: not found yet"};
const answer=(file:string,passed:boolean):readonly [string,LandBaselineRepeatV1]=>[file,{passed,names:passed?[]:[NAME],detail:passed?"":"error: again"}];
const split=async(row:(typeof fixture.cases)[number],language:"en"|"de",extra:Partial<Parameters<typeof landBaselineSplitV1>[0]>={})=>{
 let asked=0;
 const port:LandBaselinePortV1=async request=>request.files.map(file=>({file,status:row.live as "passed"|"failed"|"unknown",names:row.liveNames,cached:true}));
 const result=await landBaselineSplitV1({failures:[failure],port,language,retry:async files=>{asked++;return new Map(files.map(file=>answer(file,row.rerun)));},...extra});
 return {asked,unsteady:result.unsteady.includes(FILE),refused:result.refused.some(found=>found.file===FILE),warnings:result.warnings,suffix:result.suffix.get(FILE)??""};
};

test("the repeat plan, the verdict of a repeat and the independent Python reading agree",()=>{
 const plans=fixture.plans.map(row=>landBaselineRepeatPlanV1({files:row.files,repeated:new Set(row.repeated),times:row.times as Record<string,number>})),greens=fixture.greens.map(row=>landBaselineRepeatGreenV1(row.live,row.repeat===null?undefined:{...row.repeat,detail:""}));
 expect(plans).toEqual(fixture.plans.map(row=>({repeat:row.repeat,refused:row.refused as Record<string,never>})));
 expect(greens).toEqual(fixture.greens.map(row=>row.green));
 const python=testPythonV1();
 if(python===null)throw Error("A Python 3 interpreter is required for the independent implementation");
 const run=spawnSync(python,["-I",join(import.meta.dir,"🐍️.py")],{input:JSON.stringify({policy:LAND_BASELINE_POLICY_V1,plans:fixture.plans,greens:fixture.greens}),encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 expect(JSON.parse(run.stdout)).toEqual({plans,greens});
});

test("a red whose failing tests are green on the live tree runs exactly once more",async()=>{
 for(const row of fixture.cases){const {warnings,suffix,...got}=await split(row,"en");expect(got,row.name).toEqual({asked:row.asked,unsteady:row.unsteady,refused:row.refused});if(row.unsteady)expect(warnings.join("\n"),row.name).toContain(`${FILE}: red once with the stage (${NAME})`);}
 expect((await split(fixture.cases[1]!,"en")).suffix).toContain("red again on its one repeat");
 expect((await split(fixture.cases[0]!,"de")).warnings.join("\n")).toContain("unbeständig");
});

test("a suite law, a second repeat in one landing and a file that was unsteady too often are never repeated",async()=>{
 const row=fixture.cases[0]!,repeated=new Set<string>();
 expect((await split(row,"en",{fresh:[FILE]})).asked).toBe(0);
 expect((await split(row,"en",{repeated})).asked).toBe(1);
 const again=await split(row,"en",{repeated});
 expect([again.asked,again.refused]).toEqual([0,true]);expect(again.suffix).toContain("already repeated once");
 const often=await split(row,"en",{history:()=>LAND_BASELINE_POLICY_V1.unsteadyTimesBeforeRed});
 expect([often.asked,often.refused]).toEqual([0,true]);expect(often.suffix).toContain("it counts as red");
});

test("an unsteady file is recorded with both results, the load and the stage in a bounded ledger Ajv accepts",async()=>{
 const root=realpathSync(mkdtempSync(join(tmpdir(),"unsteady-ledger-"))),week=LAND_BASELINE_POLICY_V1.unsteadyWindowMilliseconds;
 try{
  for(const at of [1000,2000])await split(fixture.cases[0]!,"en",{stage:"s",host:()=>({load:60,cpus:10}),record:rows=>void landBaselineUnsteadyV1(root,rows,at)});
  const ledger=JSON.parse(readFileSync(landBaselineLedgerPathV1(root),"utf8"));
  expect(ledger.unsteady).toEqual([{file:FILE,names:[NAME],first:failure.detail,second:"passed",load:60,cpus:10,stage:"s",times:[1000,2000]}]);
  const validate=new Ajv({strict:false}).compile({$ref:"#/definitions/Ledger",definitions:schema.definitions});
  expect(validate(ledger),JSON.stringify(validate.errors)).toBe(true);
  expect(landBaselineUnsteadyListV1(root,2000+week-1)[0]!.times).toEqual([2000]);
  expect(landBaselineUnsteadyListV1(root,2000+week)).toEqual([]);
 }finally{rmSync(root,{recursive:true,force:true});}
});
