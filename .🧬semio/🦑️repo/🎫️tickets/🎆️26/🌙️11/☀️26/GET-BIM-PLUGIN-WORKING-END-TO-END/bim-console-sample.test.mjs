import {Database} from "bun:sqlite";
import {test,expect} from "bun:test";
import {spawnSync} from "node:child_process";
import {readFileSync} from "node:fs";
import {fileURLToPath} from "node:url";
import {sampledConsoleLogV1,guestConsoleModeV1,guestConsolePrefixV1} from "./bim-console-sample.mjs";
const fixture=JSON.parse(readFileSync(new URL("./bim-console-sample-fixture.json",import.meta.url),"utf8"));
test("sampling matches SQLite and preserves non-trace output",()=>{let now=0;const actual=[];const log=sampledConsoleLogV1((...args)=>actual.push(args),()=>now);for(const row of fixture.messages){now=row.ms;log(row.text)}const oracle=spawnSync("python3",[fileURLToPath(new URL("./bim-console-sample-oracle.py",import.meta.url))],{input:JSON.stringify(fixture),encoding:"utf8"});expect(oracle.status,oracle.stderr).toBe(0);const expected=JSON.parse(oracle.stdout);expect(expected).toEqual(fixture.messages.map(x=>x.allow));expect(actual.map(x=>x[0])).toEqual(fixture.messages.filter(x=>x.allow).map(x=>x.text));});
test("sampling requires guarded pinned House with guest diagnostics on",()=>{const good={BIM_SMOKE_GUEST_CONSOLE:"sample",BIM_SMOKE_GUEST_DIAGNOSTICS:"1",BIM_SMOKE_GBXML_GUARD:"1",BIM_SMOKE_COMPONENT_SHA256:"a".repeat(64)};expect(guestConsoleModeV1({},"office",undefined,false)).toBe(false);expect(guestConsoleModeV1(good,"house","gbxml",false)).toBe("sample");expect(guestConsoleModeV1({...good,BIM_SMOKE_GUEST_CONSOLE:"slots"},"house","gbxml",false)).toBe("slots");for(const bad of [{...good,BIM_SMOKE_GUEST_DIAGNOSTICS:"0"},{...good,BIM_SMOKE_GBXML_GUARD:"0"},{...good,BIM_SMOKE_COMPONENT_SHA256:"no"},{...good,BIM_SMOKE_GUEST_CONSOLE:"other"}])expect(()=>guestConsoleModeV1(bad,"house","gbxml",false)).toThrow();expect(()=>guestConsoleModeV1(good,"office","gbxml",false)).toThrow();expect(()=>guestConsoleModeV1(good,"house","ifc",false)).toThrow();expect(()=>guestConsoleModeV1(good,"house","gbxml",true)).toThrow()});

import {runInNewContext} from "node:vm";
test("generated worker prefix preserves errors and warnings and samples only named trace logs",()=>{
 let now=0;const logs=[],warnings=[],errors=[],info=[];const fake={log:(...v)=>logs.push(v),warn:(...v)=>warnings.push(v),error:(...v)=>errors.push(v),info:(...v)=>info.push(v)};runInNewContext(guestConsolePrefixV1(),{console:fake,performance:{now:()=>now}});fake.log("[actor] [TRACE] turn phase ingress");fake.log("[actor] [TRACE] turn phase render");fake.warn("warning");fake.error("original-turn.semantic failure");fake.log("[actor] [TRACE] original-turn.semantic fail");now=1000;fake.log("[actor] [TRACE] turn phase publish");expect(logs.map(v=>v[0])).toEqual(["[actor] [TRACE] turn phase ingress","[actor] [TRACE] original-turn.semantic fail","[actor] [TRACE] turn phase publish"]);expect(warnings).toEqual([["warning"]]);expect(errors).toEqual([["original-turn.semantic failure"]]);expect(info[0][0]).toContain("sampled actor trace")
});

test("isolates WASI typed-operation slot messages", () => {
 let tick=()=>{};
 const debug=[],info=[],warn=[];
 const fake={log:()=>{},debug:(...args)=>debug.push(args[0]),info:(...args)=>info.push(args[0]),warn:(...args)=>warn.push(args[0])};
 runInNewContext(guestConsolePrefixV1("slots"),{console:fake,performance:{now:()=>0},setInterval:callback=>{tick=callback}});
 const slot=fixture.slotMessages[0].text;
 const db=new Database(":memory:");
 try {
  const oracle=db.query("SELECT NOT (?1='debug' AND instr(?2,'[TRACE] typed-operation slots ')=1) AS allowed");
  for(const row of fixture.slotMessages){
   expect(Boolean(oracle.get(row.level,row.text).allowed)).toBe(row.allowed);
   for(let unit=0;unit<row.repeats;unit++)fake[row.level](row.text);
  }
 } finally {db.close()}
 tick();tick();
 expect(debug).toEqual(["[TRACE] turn phase publish"]);
 expect(warn).toEqual([slot]);
 expect(info).toEqual(["[BIM guest console] suppressed WASI typed-operation slots","[BIM guest console] suppressed 4096 typed-operation slot messages"]);
});

test("observe mode leaves diagnostics intact for the rebuilt component", () => {
 const environment={BIM_SMOKE_GUEST_CONSOLE:"observe",BIM_SMOKE_GUEST_DIAGNOSTICS:"1",BIM_SMOKE_GBXML_GUARD:"1",BIM_SMOKE_COMPONENT_SHA256:"a".repeat(64)};
 expect(guestConsoleModeV1(environment,"house","gbxml",false)).toBe("observe");
 expect(guestConsolePrefixV1("observe")).toBe("");
});
