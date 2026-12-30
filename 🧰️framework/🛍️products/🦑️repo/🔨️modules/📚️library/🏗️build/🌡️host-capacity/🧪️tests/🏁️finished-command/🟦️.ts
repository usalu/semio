import {afterAll,expect,test} from "bun:test";
import {spawn} from "node:child_process";
import {mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {runBuildDoorV1,buildDoorProcessPortsV1} from "../../../🚪️door/🟦️.ts";
import vectors from "./vectors.json" with {type:"json"};

const roots:string[]=[],fresh=()=>{const root=mkdtempSync(join(tmpdir(),"fc-"));roots.push(root);return root;};
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});

for(const row of vectors.cases)test.skipIf(process.platform==="win32")(`⛳️ ${row.name}`,async()=>{
 const directory=fresh(),scenario={limits:{...vectors.limitsMilliseconds,..."limits" in row?row.limits:{}},..."leftover" in row?{leftover:row.leftover}:{},..."recordingTakes" in row?{recordingTakes:row.recordingTakes}:{}};
 const started=Date.now(),child=spawn(process.execPath,[join(import.meta.dir,"📜️driver.ts"),directory,JSON.stringify(scenario),row.script],{stdio:["ignore","pipe","pipe"]});
 let bytes=0,diagnostics="";child.stdout.on("data",chunk=>{bytes+=chunk.length;});child.stderr.on("data",chunk=>{diagnostics+=chunk;});
 const code=await new Promise<number|null>(resolve=>child.once("close",resolve));
 expect({code,diagnostics:code===row.status?"":diagnostics}).toEqual({code:row.status,diagnostics:""});
 if(row.says===null)expect(diagnostics).not.toContain("still alive");
 else for(const words of [row.says.en,row.says.de,row.says.phase,"still alive","nach dem Ende"])expect(diagnostics).toContain(words);
 if("atLeast" in row)expect(Date.now()-started).toBeGreaterThanOrEqual(row.atLeast!);
 if("bytes" in row)expect(bytes).toBe(row.bytes!);
},90000);

/** 🛎️ Only the process of `capacity run` gets the guard: services and watchers are never given one, so no bound can end them. */
for(const row of vectors.services)test(`⛳️ the front door creates ${row.guards} guard(s) for ${row.name}`,async()=>{
 let guards=0;const given:unknown[]=[];
 await runBuildDoorV1(fresh(),row.args,{SEMIO_LANGUAGE:"en"},{...buildDoorProcessPortsV1(),settle:async()=>{guards++;return{started:()=>{},exited:()=>{},recording:()=>{},returned:()=>{}};},write:()=>{},error:()=>{},exit:()=>{},restart:async run=>run(),
  load:async()=>new Proxy({},{get:(_,key)=>key==="then"?undefined:async(_args:unknown,context:{settle?:unknown})=>{given.push(context?.settle);return 0;}})});
 expect(guards).toBe(row.guards);
 if(row.guards>0)expect(given[0]).toBeDefined();
});
