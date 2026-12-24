/** 🎲️ Contract: a test file that is red on the stage and green on the live tree runs again, alone, up to the declared number of times before it refuses the landing; green then, it is flaky, named in a report and recorded with its message in the ledger of the live reds.
 * @see ../../🧬️schema/🔣️.json */
import Ajv from "ajv";
import {expect,test} from "bun:test";
import {mkdtempSync,readFileSync,realpathSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {LAND_BASELINE_POLICY_V1,landBaselineFlakyV1,landBaselineLedgerPathV1,landBaselineSplitV1,type LandBaselinePortV1} from "../../🟦️.ts";
import schema from "../../🧬️schema/🔣️.json";
import fixture from "./🔣️.json";

const FILE="lib/🧪️tests/🟦️.ts",NAME="a racy one",failure={file:FILE,names:[NAME],detail:"error: not found yet"};
const split=async(row:(typeof fixture.cases)[number],language:"en"|"de",record?:Parameters<typeof landBaselineSplitV1>[0]["record"])=>{
 const reruns=[...row.reruns];let asked=0;
 const port:LandBaselinePortV1=async request=>request.files.map(file=>({file,status:row.live as "passed"|"failed"|"unknown",names:row.live==="failed"?[NAME]:[],cached:true}));
 const result=await landBaselineSplitV1({failures:[failure],port,language,record,retry:async files=>{asked++;return new Set(reruns.shift()===true?files:[]);}});
 return {asked,flaky:result.flaky.includes(FILE),refused:result.refused.some(found=>found.file===FILE),warnings:result.warnings};
};

test("a red that is green on the live tree runs again up to the declared number of times",async()=>{
 expect(LAND_BASELINE_POLICY_V1.flakyReruns).toBe(2);
 for(const row of fixture.cases){const {warnings,...got}=await split(row,"en");expect(got,row.name).toEqual({asked:row.asked,flaky:row.flaky,refused:row.refused});if(row.flaky)expect(warnings.join("\n"),row.name).toContain(`${FILE}: red once here (${NAME})`);}
 expect((await split(fixture.cases[0]!,"de")).warnings.join("\n")).toContain("gilt als unzuverlässig (flaky)");
});

test("a flaky file is recorded with its message and count in a ledger Ajv accepts",async()=>{
 const root=realpathSync(mkdtempSync(join(tmpdir(),"flaky-ledger-")));
 try{
  for(const at of [1000,2000])await split(fixture.cases[0]!,"en",rows=>void landBaselineFlakyV1(root,rows,at));
  const ledger=JSON.parse(readFileSync(landBaselineLedgerPathV1(root),"utf8"));
  expect(ledger.flaky).toEqual([{file:FILE,names:[NAME],message:failure.detail,at:2000,count:2}]);
  const validate=new Ajv({strict:false}).compile({$ref:"#/definitions/Ledger",definitions:schema.definitions});
  expect(validate(ledger),JSON.stringify(validate.errors)).toBe(true);
 }finally{rmSync(root,{recursive:true,force:true});}
});
