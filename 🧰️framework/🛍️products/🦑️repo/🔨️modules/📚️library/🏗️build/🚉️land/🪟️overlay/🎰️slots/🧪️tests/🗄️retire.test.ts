import {expect,test} from "bun:test";
import {spawn,spawnSync} from "node:child_process";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,readdirSync,renameSync,rmSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {landOverlayMarkerV1} from "../../🟦️.ts";
import {landRetireDecisionV1,landRetireOverlaySlotV1,landTryOverlaySlotV1,type LandOverlayRetiredV1} from "../🟦️.ts";

const scratch=(body:(base:string)=>Promise<void>)=>async()=>{const root=mkdtempSync(join(tmpdir(),"land-retire-"));mkdirSync(join(root,"base"));try{await body(join(root,"base"));}finally{rmSync(root,{recursive:true,force:true});}};
const slot=(base:string,name:string,used:number,finished:boolean=true)=>{
 mkdirSync(join(base,name),{recursive:true});writeFileSync(join(base,name,"file"),name);if(finished)writeFileSync(join(base,name,landOverlayMarkerV1),"1\n");
 writeFileSync(join(base,name+".sync.json"),"{}");utimesSync(join(base,name+".sync.json"),used,used);
};
const pool=(base:string)=>{slot(base,"warm-0",1000);slot(base,"warm-1",2000);};
const yes=()=>true;
const reason=(answer:LandOverlayRetiredV1)=>answer.retired?"retired":answer.reason;

test("the refusal of every combination of facts equals the python oracle",()=>{
 const cases=JSON.parse(spawnSync("python3",["-I",join(import.meta.dir,"🐍️slot-retire.py")],{encoding:"utf8"}).stdout) as {facts:Parameters<typeof landRetireDecisionV1>[0];reason:string|null}[];
 expect(cases.length).toBe(64);
 for(const row of cases)expect<unknown[]>([row.facts,landRetireDecisionV1(row.facts)??null]).toEqual([row.facts,row.reason]);
});

test("a retired slot is renamed with its set-aside folder, sync record and package list, keeps every byte and leaves no lock",scratch(async base=>{
 pool(base);mkdirSync(join(base,"warm-0.real"));writeFileSync(join(base,"warm-0.packages.json"),"{}");
 const asked:string[]=[],answer=await landRetireOverlaySlotV1(base,"warm-0",overlay=>{asked.push(overlay);expect(existsSync(join(base,"warm-0.lock/pid"))).toBe(true);return true;});
 expect(asked).toEqual([join(base,"warm-0")]);
 if(!answer.retired)throw Error(answer.reason);
 expect(answer.path).toMatch(/trash-warm-0-[0-9a-f]{6}$/u);
 expect(readFileSync(join(answer.path,"file"),"utf8")).toBe("warm-0");
 for(const suffix of [".real",".sync.json",".packages.json"])expect(existsSync(answer.path+suffix)).toBe(true);
 expect(readdirSync(base).filter(name=>name.startsWith("warm-0"))).toEqual([]);
}));

test("missing, declined, last finished, last used and queued refuse and change nothing",scratch(async base=>{
 pool(base);const before=()=>readdirSync(base).sort();const names=before();
 expect(reason(await landRetireOverlaySlotV1(base,"warm-3",yes))).toBe("missing");
 expect(reason(await landRetireOverlaySlotV1(base,"pool-0",yes))).toBe("missing");
 expect(reason(await landRetireOverlaySlotV1(base,"warm-0",()=>false))).toBe("declined");
 expect(reason(await landRetireOverlaySlotV1(base,"warm-1",yes))).toBe("last-used");
 rmSync(join(base,"warm-1",landOverlayMarkerV1));
 expect(reason(await landRetireOverlaySlotV1(base,"warm-0",yes))).toBe("last-finished");
 writeFileSync(join(base,"warm-1",landOverlayMarkerV1),"1\n");
 mkdirSync(base+".queue");writeFileSync(join(base+".queue","ticket"),String(process.pid));
 expect(reason(await landRetireOverlaySlotV1(base,"warm-0",yes))).toBe("queued");
 expect(reason(await landRetireOverlaySlotV1(base,"warm-0",yes,{alive:()=>false}))).toBe("retired");
 expect(names).toContain("warm-0");
}));

test("a failed second rename undoes the first: all or nothing",scratch(async base=>{
 pool(base);const before=readdirSync(base).sort();
 await expect(landRetireOverlaySlotV1(base,"warm-0",yes,{rename:(from,to)=>{if(from.endsWith(".sync.json"))throw Error("refused");renameSync(from,to);}})).rejects.toThrow("refused");
 expect(readdirSync(base).sort()).toEqual(before);
}));

test("a landing of another process that takes the slot between the look and the lock keeps it",scratch(async base=>{
 pool(base);const module=new URL("../🟦️.ts",import.meta.url).href,held=join(base,"held");
 let child:ReturnType<typeof spawn>|undefined;
 try{
  const answer=await landRetireOverlaySlotV1(base,"warm-0",yes,{looked:async()=>{
   child=spawn(process.execPath,["-e",`import {landTryOverlaySlotV1} from ${JSON.stringify(module)};import {writeFileSync} from "node:fs";const taken=landTryOverlaySlotV1(process.env.POOL,{host:{totalMegabytes:1e9,freeDiskMegabytes:1e12,reserveDiskMegabytes:0}});writeFileSync(process.env.HELD,taken.overlay);setTimeout(()=>{},60000);`],{env:{...process.env,POOL:base,HELD:held},stdio:["ignore","ignore","inherit"]});
   let over=false;child.on("close",()=>{over=true;});
   const deadline=Date.now()+30000;
   while(!existsSync(held)||!readFileSync(held,"utf8")){if(over||Date.now()>deadline)throw Error("the landing did not take a slot");await new Promise(done=>setTimeout(done,10));}
  }});
  expect(readFileSync(held,"utf8")).toBe(join(base,"warm-0"));
  expect(reason(answer)).toBe("in-use");
  expect(existsSync(join(base,"warm-0/file"))).toBe(true);
  expect(readFileSync(join(base,"warm-0.lock/pid"),"utf8")).toBe(String(child!.pid));
 }finally{child?.kill("SIGKILL");}
}),60000);
