import {test,expect} from "bun:test";
import {resolve,join} from "node:path";
import {readFileSync} from "node:fs";
import contract from "./hub-acceptance-contract.json";
import schema from "./hub-acceptance-verdict.schema.json";
import Ajv2020 from "ajv/dist/2020";
import {capacityForV1} from "./hub-two-user-capacity.ts";
import budgets from "./hub-two-user-capacity.json";
import policy from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json";
import {verifyVerdictsV1,matchOwnerV1} from "./hub-acceptance-contract.ts";
const rows=contract.steps.map(step=>({step:"en: "+step,pass:true,evidence:{}}));
test("complete actual Hub verdicts only",()=>{expect(verifyVerdictsV1(rows,"en")).toBe(true);expect(verifyVerdictsV1(rows.slice(1),"en")).toBe(false);expect(verifyVerdictsV1([...rows,rows[0]],"en")).toBe(false);expect(verifyVerdictsV1([...rows,{step:"en: page errors",pass:false,evidence:{}}],"en")).toBe(false);expect(verifyVerdictsV1(rows,"de")).toBe(false);});
test("owner exact run cut origin and data root",()=>{const s={version:1,directory:resolve("data"),runId:"a".repeat(32),origin:"http://127.0.0.1:8789",profileId:"profile",sourceDigest:"b".repeat(64)};const r={version:1,pid:2,runId:s.runId,origin:s.origin,sourceDigest:s.sourceDigest,binaryPath:resolve("bin/hub"),dataRoot:s.directory};expect(matchOwnerV1(s,r)).toBe(true);expect(matchOwnerV1(s,{...r,sourceDigest:"c".repeat(64)})).toBe(false);expect(matchOwnerV1(s,{...r,dataRoot:resolve("other")})).toBe(false);});

test("declarative roster matches the authored Hub journey",()=>{const text=readFileSync(join(import.meta.dir,"journey-collaboration.ts"),"utf8");const begin=text.indexOf("async function hubSteps("),end=text.indexOf("async function journey(",begin);expect(begin).toBeGreaterThanOrEqual(0);expect(end).toBeGreaterThan(begin);const actual=[...text.slice(begin,end).matchAll(/(?:prerequisite|a\.step|fresh\.step)\(\s*"([^"]+)"/g)].map(row=>row[1]);expect(actual).toEqual(contract.steps);expect(contract.steps.length).toBe(13);});

test("Ajv 2020 agrees with the neutral verdict law",()=>{const validate=new Ajv2020({strict:false}).compile(schema);for(const language of ["en","de"]){const complete=contract.steps.map(step=>({step:language+": "+step,pass:true,evidence:{}}));const cases=[[complete,true],[complete.slice(1),false],[[...complete.slice(1),complete[1]],false],[complete.map((row,index)=>index?row:{...row,pass:false}),false],[[...complete,{step:language+": page errors",pass:false,evidence:{}}],false],[complete.map((row,index)=>index?row:{...row,evidence:null}),false]] as const;for(const [value,expected] of cases){expect(validate(value)).toBe(expected);expect(verifyVerdictsV1(value,language)).toBe(expected);}}});

test("authored capacity roster preserves compiler and browser floors",()=>{const {script,service}=policy.hostCapacity.kinds;expect(capacityForV1("owner")).toEqual({megabytes:3072,cpu:2});expect(capacityForV1("browser")).toEqual({megabytes:3072,cpu:2});expect(capacityForV1("relay")).toEqual(script);expect(capacityForV1("users")).toEqual(script);expect(capacityForV1("serve")).toEqual(service);const concurrent=["owner","relay","serve","browser"] as const;expect(concurrent.reduce((n,role)=>n+capacityForV1(role).megabytes,0)).toBe(8960);expect(concurrent.reduce((n,role)=>n+capacityForV1(role).cpu,0)).toBe(6);expect(Object.keys(budgets).sort()).toEqual(["browser","owner","relay","serve","users"]);});

test("real supervisor launches every process under its declared role",()=>{const text=readFileSync(join(import.meta.dir,"hub-two-user-runner.ts"),"utf8");const actual=[...text.matchAll(/start\("(owner|users|relay|serve|browser)","([^"]+)"/g)].map(row=>[row[1],row[2]]);expect(actual).toEqual([["owner","release Hub"],["users","local user provisioning"],["relay","relay"],["serve","Sourcing host"],["browser","collaboration journey "]]);expect(text).toContain("const budget=capacityForV1(role)");expect(text).toContain("--memory=\u0024{budget.megabytes}");expect(text).toContain("--cpu=\u0024{budget.cpu}");});
