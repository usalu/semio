/** 🧪️ What a landing kept is run once more, and a failure there switches the narrow recheck off. */
import {expect,test} from "bun:test";
import {mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import vectors from "./🔣️.json";
import {landShadowRuleV1,landShadowRunsV1,landShadowSettleV1,landShadowStartV1,landShadowVerdictV1} from "../🟦️.ts";

test("only a failure a worker reported is a finding",()=>{
 for(const row of vectors.verdicts)expect(landShadowVerdictV1(row.code,row.output)).toBe(row.verdict as "passed");
});

test("the first landings are compared, and a finding switches the narrow mode off",()=>{
 const root=mkdtempSync(join(tmpdir(),"shadow-")),rule={narrow:true,ignored:[],shadowLandings:1},started:string[][]=[],start=(command:readonly string[])=>{started.push([...command]);};
 try{
  const kept=[{changed:3,gates:["suite-law","typecheck"],tests:["a/🧪️tests/🟦️.ts"]}];
  expect(landShadowStartV1(root,root,"one",kept,rule,{},start)).toBe(true);
  expect(landShadowStartV1(root,root,"two",kept,rule,{},start)).toBe(false);
  expect(started.length).toBe(1);
  const record={version:1 as const,id:"one",gates:["suite-law"],tests:["a/🧪️tests/🟦️.ts"]};
  expect(landShadowRunsV1(record,["law/🧪️tests/🟦️.ts"]).map(run=>run.args.at(-1))).toEqual(["a/🧪️tests/🟦️.ts","law/🧪️tests/🟦️.ts"]);
  landShadowSettleV1(root,record,[{check:"test:a",verdict:"passed"}]);
  expect(landShadowRuleV1(root,rule).narrow).toBe(true);
  landShadowSettleV1(root,record,[{check:"test:a",verdict:"failed"}]);
  expect(landShadowRuleV1(root,rule).narrow).toBe(false);
 }finally{rmSync(root,{recursive:true,force:true});}
});
