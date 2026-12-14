import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import cases from "./🧾️kick-refusal.json";
import schema from "../🧬️schema/🔣️.json";
import {imageKickRefusalTextV1,imageKickRefusalV1} from "../🧰️maintenance/🟦️.ts";

const LIMIT=34359738368;

test("an online return that gave nothing back is named by its cause, never by a guess about compilers, with an independent oracle",()=>{
 const oracle=spawnSync("python3",["-I","-c",`import json,sys\nr=json.load(sys.stdin)\nL=${LIMIT}\ndef f(x):\n  if x["imageBytes"] is not None and x["imageBytes"]>L: return "kick-oversize"\n  if x["backoffUntilMs"] is not None and x["backoffUntilMs"]>x["nowMs"]: return "kick-backoff"\n  return "kick-ineffective" if x["effective"] is False else "kick-unavailable"\nprint(json.dumps([f(x) for x in r]))`],{input:JSON.stringify(cases),encoding:"utf8"});
 expect(oracle.status).toBe(0);
 expect(JSON.parse(oracle.stdout)).toEqual(cases.map(row=>row.reason));
 expect(cases.map(row=>imageKickRefusalV1({imageBytes:row.imageBytes??undefined,backoffUntilMs:row.backoffUntilMs??undefined,nowMs:row.nowMs,effective:row.effective??undefined,unmapLimitBytes:LIMIT}))).toEqual((cases.map(row=>row.reason)) as never);
});

test("every cause is a reason of the reclaim receipt schema and has a text in both languages",()=>{
 for(const reason of ["kick-oversize","kick-backoff","kick-ineffective","kick-unavailable"] as const){
  expect(schema.$defs.ImageReclaimSkipReason.enum).toContain(reason);
  const [english,german]=imageKickRefusalTextV1(reason).split(" / ");
  expect(english!.length).toBeGreaterThan(20);expect(german!.length).toBeGreaterThan(20);expect(english).not.toBe(german);
 }
});
