import {expect,test} from "bun:test";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,realpathSync,renameSync,rmSync,statSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {fileToolReceiptStoreV1,toolCopyFingerprintV1,TOOL_RECEIPT_POLICY_V1} from "../../../../🧰️tool-setup/🧾️receipts/🟦️.ts";
import type {ToolContextV1,ToolRowV1} from "../../../../🧰️tool-setup/🟦️.ts";
import {machineTestFileNeedsPortsV1} from "../../🟦️.ts";
import {keptToolsV1,type KeptToolsV1} from "../🟦️.ts";

const DAY=TOOL_RECEIPT_POLICY_V1.maximumAgeMilliseconds,signal=new AbortController().signal;
/** 🧪️ One tool of a scratch machine: its pin stands in a file, its program is found in one of two folders, and the clock is given. */
const world=()=>{
 const root=realpathSync(mkdtempSync(join(tmpdir(),"kept-tools-"))),suffix=process.platform==="win32"?".exe":"",program=join(root,"b","tool"+suffix),earlier=join(root,"a","tool"+suffix),pin=join(root,"pin.json");let now=1_800_000_000_000;
 mkdirSync(join(root,"a"));mkdirSync(join(root,"b"));writeFileSync(program,"program");
 const row=(extra:object={}):ToolRowV1=>({id:"tool",pin:{format:"json",file:"pin.json",pointer:"/version"},locate:[{kind:"path",names:["tool"],directories:[join(root,"a"),join(root,"b")]}],setup:{kind:"manual"},probe:{mode:"version",arguments:["--version"]},...extra}) as unknown as ToolRowV1;
 const receipts={store:fileToolReceiptStoreV1(join(root,"receipts")),fingerprint:(_:ToolRowV1,location:string|null)=>location===null?undefined:toolCopyFingerprintV1(location),now:()=>now};
 const context={root,environment:{},platform:process.platform,home:root,exists:existsSync,read:(path:string)=>readFileSync(path,"utf8")} as unknown as ToolContextV1,pinned=(version:string):void=>writeFileSync(pin,JSON.stringify({version}));pinned("1.2.3");
 return{root,program,earlier,pinned,kept:(extra:object={})=>keptToolsV1({context,receipts,rows:()=>row(extra)}),advance:(milliseconds:number)=>{now+=milliseconds;},end:()=>rmSync(root,{recursive:true,force:true})};
};

test("the ports ask for a tool once, then not again while its check holds, and a tool that failed is never remembered",async()=>{
 const root=realpathSync(mkdtempSync(join(tmpdir(),"kept-ports-")));try{
  const log=join(root,"calls"),repo=join(root,"repo"),known=new Set<string>(),kept:KeptToolsV1={current:id=>known.has(id),remember:id=>{known.add(id);}};
  writeFileSync(repo,`#!/bin/sh\necho "$3" >> "${log}"\n[ "$3" != broken ]\n`,{mode:0o755});
  const ports=machineTestFileNeedsPortsV1({root,repo,environment:{PATH:process.env.PATH},platform:"linux",kept:async()=>kept}),calls=():number=>existsSync(log)?statSync(log).size:0;
  if(process.platform==="win32")return;
  expect(await ports.present(["one","broken"],signal)).toEqual(["one"]);const first=calls();expect(first).toBeGreaterThan(0);expect([...known]).toEqual(["one"]);
  expect(await ports.present(["one"],signal)).toEqual(["one"]);expect(calls()).toBe(first);
  expect(await ports.present(["broken"],signal)).toEqual([]);expect(calls()).toBeGreaterThan(first);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("without a repo binary nothing is remembered as present, and receipts that cannot be opened mean asking",async()=>{
 const kept:KeptToolsV1={current:()=>true,remember:()=>{}},ports=machineTestFileNeedsPortsV1({root:tmpdir(),repo:undefined,environment:{},platform:"linux",kept:async()=>kept});
 expect(await ports.present(["one"],signal)).toEqual([]);
 const asked=machineTestFileNeedsPortsV1({root:tmpdir(),repo:process.platform==="win32"?process.execPath:"/usr/bin/true",environment:{},platform:"linux",kept:async()=>undefined});if(process.platform!=="win32")expect(await asked.present(["one"],signal)).toEqual(["one"]);
});

test("a check holds for a day; a changed file, even one of the same size and time, a damaged receipt, a changed pin, another copy found first, a missing file and a tool checked another way are asked again",()=>{
 const w=world(),holds=(extra:object={}):boolean=>w.kept(extra).current("tool"),remember=():void=>w.kept().remember("tool");try{
  expect(holds(),"never checked").toBe(false);remember();expect(holds()).toBe(true);
  w.advance(DAY);expect(holds()).toBe(true);w.advance(1);expect(holds(),"older than a day").toBe(false);remember();
  expect(holds({probe:{mode:"hook"}}),"checked by a script").toBe(false);expect(holds({complete:{}}),"must hold more than its program").toBe(false);
  utimesSync(w.program,1,1);expect(holds(),"another file").toBe(false);remember();expect(holds()).toBe(true);
  const old=statSync(w.program);writeFileSync(w.program+".new","PROGRAM");utimesSync(w.program+".new",old.atimeMs/1000,old.mtimeMs/1000);renameSync(w.program+".new",w.program);const changed=statSync(w.program);
  expect([changed.size,Math.trunc(changed.mtimeMs)]).toEqual([old.size,Math.trunc(old.mtimeMs)]);expect(holds(),"another program of the same size and time in the same place").toBe(false);remember();expect(holds()).toBe(true);
  const receipt=join(w.root,"receipts","tool.json"),good=readFileSync(receipt,"utf8");for(const damaged of ["","{",good.slice(0,-9),good.replace('"tool"','"other"')]){writeFileSync(receipt,damaged);expect(holds(),"a damaged receipt: "+damaged.slice(0,12)).toBe(false);}
  writeFileSync(receipt,good);expect(holds()).toBe(true);
  w.pinned("1.2.4");expect(holds(),"another pin").toBe(false);remember();expect(holds()).toBe(true);
  writeFileSync(w.earlier,"program");expect(holds(),"another copy is found first").toBe(false);rmSync(w.earlier);expect(holds()).toBe(true);
  rmSync(w.program);expect(holds(),"no file").toBe(false);
  w.kept({probe:{mode:"hook"}}).remember("tool");expect(holds()).toBe(false);
 }finally{w.end();}
});
