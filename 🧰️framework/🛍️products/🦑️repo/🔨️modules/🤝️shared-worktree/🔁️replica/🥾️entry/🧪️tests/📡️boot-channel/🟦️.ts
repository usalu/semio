import {afterAll,expect,setDefaultTimeout,test} from "bun:test";
import {createHash} from "node:crypto";
import {chmodSync,existsSync,mkdirSync,mkdtempSync,readFileSync,readdirSync,rmSync,statSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,extname,join} from "node:path";
import {bootChannelBackoffV1,bootChannelPickV1,bootChannelVerdictV1,bootChannelPolicyV1,bootChannelV1,bootVersionV1,limitsV1,verifyV1} from "../../🟨️.mjs";

setDefaultTimeout(240_000);
const sourceDirectory=join(import.meta.dirname,"..",".."),moduleRoot="🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree",readerPath="🧰️framework/🔨️modules/🏃️process/🆓️free-space/📖️statfs-reader/🟨️.mjs",readerFile=join(sourceDirectory,"..","..","..","..","..","..","🔨️modules","🏃️process","🆓️free-space","📖️statfs-reader","🟨️.mjs"),boot=`${moduleRoot}/🔁️replica/🥾️entry/`;
const scratch:string[]=[];
afterAll(()=>{for(const path of scratch)try{chmodSync(path,0o700);}catch{}for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const sha=(data:string|Uint8Array):string=>createHash("sha256").update(data).digest("hex");
const sources=():Record<string,string>=>Object.fromEntries(readdirSync(sourceDirectory).filter(name=>[".mjs",".sh",".ps1"].includes(extname(name))).map(name=>[name,readFileSync(join(sourceDirectory,name),"utf8")]));
const env=(entry:string):Record<string,string>=>({...Object.fromEntries(Object.entries(process.env).filter(([,value])=>value!==undefined) as [string,string][]),SEMIO_FLEET_ENTRY_DIR:entry});

type Box=Readonly<{base:string;entry:string;store:string;worktree:string;origin:string}>;
const box=(label:string):Box=>{
 const base=mkdtempSync(join(tmpdir(),`channel-${label}-`));scratch.push(base);
 const entry=join(base,"entry"),store=join(base,"store"),worktree=join(base,"wt"),origin=join(store,"v1","origins","w1");
 mkdirSync(worktree,{recursive:true});mkdirSync(origin,{recursive:true});mkdirSync(join(store,"v1","bootstrap","code"),{recursive:true});
 writeFileSync(join(origin,"retired.json"),JSON.stringify({version:1,reason:"scratch retirement"}));
 const run=Bun.spawnSync([process.execPath,join(sourceDirectory,"🟨️.mjs"),"install","--worktree",worktree,"--module",moduleRoot,"--store",store],{env:env(entry),stdout:"pipe",stderr:"pipe"});
 expect(run.stdout.toString()).toContain("\"installed\"");
 return {base,entry,store,worktree,origin};
};
const snapshot=(b:Box,seed:string,options:Readonly<{version:number;noReader?:boolean;tamperReader?:boolean;broken?:boolean;tamper?:boolean;pin?:boolean;name?:string;createdMs?:number}>):string=>{
 const digest=options.name??sha(seed),directory=join(b.store,"v1","bootstrap","code",digest),rows:{path:string;bytes:number;sha256:string}[]=[];
 for(const [name,original] of Object.entries(sources())){
  let text=original;
  if(extname(name)===".mjs"){
   text=text.replace(/export const bootVersionV1=\d+;/u,`export const bootVersionV1=${options.version};`);
   if(options.broken===true)text=text.replace("process.on(\"SIGTERM\",()=>{process.exit(0);});","process.on(\"SIGTERM\",()=>{process.exit(9);});");
  }
  const path=`${boot}${name}`,file=join(directory,"files",...path.split("/"));
  mkdirSync(dirname(file),{recursive:true});writeFileSync(file,options.tamper===true&&extname(name)===".mjs"?`${text}\n// tampered\n`:text);
  rows.push({path,bytes:Buffer.byteLength(text),sha256:sha(text)});
 }
 if(options.noReader!==true){
  const body=readFileSync(readerFile,"utf8"),file=join(directory,"files",...readerPath.split("/"));
  mkdirSync(dirname(file),{recursive:true});writeFileSync(file,options.tamperReader===true?`${body}\n// tampered\n`:body);
  rows.push({path:readerPath,bytes:Buffer.byteLength(body),sha256:sha(body)});
 }
 const script=`${moduleRoot}/🔁️replica/📜️script.ts`,scriptFile=join(directory,"files",...script.split("/"));
 mkdirSync(dirname(scriptFile),{recursive:true});writeFileSync(scriptFile,"export const fine=1;\n");rows.push({path:script,bytes:20,sha256:sha("export const fine=1;\n")});
 writeFileSync(join(directory,"sealed.json"),JSON.stringify({version:1,digest,createdMs:options.createdMs??Date.now(),moduleRoot,files:rows}));
 if(options.pin!==false)writeFileSync(join(b.store,"v1","bootstrap","event-pins.json"),JSON.stringify({version:1,pins:{"1":digest}}));
 return digest;
};
const snap=(entry:string):string=>JSON.stringify(readdirSync(entry).sort().map(name=>[name,existsSync(join(entry,name))&&statSync(join(entry,name)).isFile()?sha(readFileSync(join(entry,name))):""]));
const step=(b:Box,extra:Record<string,unknown>={})=>bootChannelV1({entry:b.entry,store:b.store,worktree:b.worktree,moduleRel:moduleRoot,environment:env(b.entry),limits:{...limitsV1({}),channelBackoffMs:1000,channelBackoffMaxMs:8000},say:()=>{},...extra} as never);
const retired=(b:Box)=>({bytes:readFileSync(join(b.origin,"retired.json"),"utf8"),mtime:statSync(join(b.origin,"retired.json")).mtimeMs});

test("the pinned snapshot with a newer boot program is installed, the previous one stays as boot.prev.mjs, and a retired origin is neither read nor changed",async()=>{
 const b=box("install"),before=retired(b),old=readFileSync(join(b.entry,"boot.mjs"));
 const lines:string[]=[];
 chmodSync(join(b.origin,"retired.json"),0o000);
 const digest=snapshot(b,"new",{version:bootVersionV1+1});
 expect(await step(b,{say:(line:string)=>lines.push(line)})).toBe("installed");
 expect(JSON.parse(readFileSync(join(b.entry,"entry.json"),"utf8")).bootVersion).toBe(bootVersionV1+1);
 expect(verifyV1(b.entry)).toEqual([]);
 expect(readFileSync(join(b.entry,...bootChannelPolicyV1.readerFile.split("/")),"utf8")).toBe(readFileSync(readerFile,"utf8"));
 expect(readFileSync(join(b.entry,"boot.prev.mjs")).equals(old)).toBe(true);
 expect(sha(readFileSync(join(b.entry,"boot.mjs"),"utf8"))).toBe(sha(readFileSync(join(b.store,"v1","bootstrap","code",digest,"files",...`${boot}🟨️.mjs`.split("/")),"utf8")));
 expect(existsSync(join(b.entry,bootChannelPolicyV1.stateFile))).toBe(false);
 expect(readdirSync(b.entry).filter(name=>name.startsWith(".channel-"))).toEqual([]);
 expect(lines.join("\n")).toMatch(/updated from the pinned snapshot.*Aktualisiert|aktualisiert/su);
 chmodSync(join(b.origin,"retired.json"),0o600);
 expect(retired(b)).toEqual(before);
 expect(await step(b)).toBe("idle");
});

test("a complete pin is followed before any newer unpinned snapshot, and without a pin the newest complete snapshot is followed, like the healer and the publisher",async()=>{
 const b=box("unpinned"),start=snap(b.entry);
 expect(await step(b)).toBe("idle");
 snapshot(b,"pinned-same",{version:bootVersionV1});
 snapshot(b,"unpinned-newer",{version:bootVersionV1+3,pin:false,createdMs:Date.now()+1000});
 expect(await step(b)).toBe("idle");
 expect(snap(b.entry)).toBe(start);
 rmSync(join(b.store,"v1","bootstrap","event-pins.json"));
 expect(await step(b)).toBe("installed");
 expect(JSON.parse(readFileSync(join(b.entry,"entry.json"),"utf8")).bootVersion).toBe(bootVersionV1+3);
});

test("the state of the real store: the pin names a snapshot without a closed seal (files only), a complete snapshot of the same boot generation exists, the channel skips the dangling pin and follows the newest complete snapshot",async()=>{
 const b=box("dangling"),dangling=sha("b812b6fc-dangling");
 mkdirSync(join(b.store,"v1","bootstrap","code",dangling,"files"),{recursive:true});
 writeFileSync(join(b.store,"v1","bootstrap","code",dangling,"files","tsconfig.json"),"{}");
 snapshot(b,"complete",{version:bootVersionV1+1,pin:false});
 writeFileSync(join(b.store,"v1","bootstrap","event-pins.json"),JSON.stringify({version:1,pins:{"1":dangling}}));
 expect(await step(b)).toBe("installed");
 expect(JSON.parse(readFileSync(join(b.entry,"entry.json"),"utf8")).bootVersion).toBe(bootVersionV1+1);
});

test("a corrupted snapshot is never used: a changed boot file and a seal that names another directory are incomplete, nothing is staged or counted",async()=>{
 const b=box("corrupt"),start=snap(b.entry);
 snapshot(b,"tampered",{version:bootVersionV1+1,tamper:true});
 expect(await step(b)).toBe("idle");
 snapshot(b,"misnamed",{version:bootVersionV1+1,name:sha("other-name")});
 const code=join(b.store,"v1","bootstrap","code",sha("other-name"),"sealed.json"),seal=JSON.parse(readFileSync(code,"utf8"));
 writeFileSync(code,JSON.stringify({...seal,digest:sha("something else")}));
 expect(await step(b)).toBe("idle");
 expect(snap(b.entry)).toBe(start);
 expect(existsSync(join(b.entry,bootChannelPolicyV1.stateFile))).toBe(false);
});

test("a snapshot without the statfs reader or with a changed one is incomplete: the boot program stays and nothing is staged",async()=>{
 const b=box("reader"),start=snap(b.entry);
 snapshot(b,"no-reader",{version:bootVersionV1+1,noReader:true});
 expect(await step(b)).toBe("idle");
 snapshot(b,"bad-reader",{version:bootVersionV1+2,tamperReader:true});
 expect(await step(b)).toBe("idle");
 expect(snap(b.entry)).toBe(start);
 expect(readdirSync(b.entry).filter(name=>name.startsWith(".channel-"))).toEqual([]);
});

test("a boot program that fails its own self-test is refused, the installed one and its manifest stay byte for byte, attempts are bounded and spaced by their backoff",async()=>{
 const b=box("broken"),start=snap(b.entry),lines:string[]=[],say=(line:string)=>lines.push(line);
 const digest=snapshot(b,"broken",{version:bootVersionV1+1,broken:true});
 const stateFile=join(b.entry,bootChannelPolicyV1.stateFile);
 expect(await step(b,{now:1000,say})).toBe("refused");
 let state=JSON.parse(readFileSync(stateFile,"utf8"));
 expect(state).toMatchObject({digest,attempts:1,nextMs:2000});
 expect(snap(b.entry).replace(/\["boot-channel.json","[0-9a-f]*"\],?/u,"")).toBe(start.replace(/\["boot-channel.json","[0-9a-f]*"\],?/u,""));
 expect(JSON.parse(readFileSync(join(b.entry,"entry.json"),"utf8")).bootVersion).toBe(bootVersionV1);
 expect(await step(b,{now:1500})).toBe("wait");
 expect(await step(b,{now:2000})).toBe("refused");
 expect(JSON.parse(readFileSync(stateFile,"utf8"))).toMatchObject({attempts:2,nextMs:4000});
 let now=4000;
 for(const expected of [3,4,5]){expect(await step(b,{now})).toBe("refused");state=JSON.parse(readFileSync(stateFile,"utf8"));expect(state.attempts).toBe(expected);now=state.nextMs;}
 expect(await step(b,{now:now+10_000_000})).toBe("stop");
 expect(JSON.parse(readFileSync(stateFile,"utf8")).attempts).toBe(5);
 expect(lines.join("\n")).toMatch(/refused.*abgelehnt/su);
 const good=snapshot(b,"good",{version:bootVersionV1+1});
 expect(good).not.toBe(digest);
 expect(await step(b,{now:now+10_000_001})).toBe("installed");
 expect(JSON.parse(readFileSync(join(b.entry,"entry.json"),"utf8")).bootVersion).toBe(bootVersionV1+1);
});

test("a cancelled update leaves the installed boot program untouched",async()=>{
 const b=box("cancel"),start=snap(b.entry),controller=new AbortController();
 snapshot(b,"cancel",{version:bootVersionV1+1});
 const pending=step(b,{signal:controller.signal});
 setTimeout(()=>{controller.abort();},150);
 expect(await pending).toBe("cancelled");
 expect(snap(b.entry)).toBe(start);
 expect(await step(b,{signal:controller.signal})).toBe("idle");
});

test("a lower or equal pinned boot version is never installed, even when the installed program is damaged elsewhere",async()=>{
 const b=box("downgrade"),start=snap(b.entry);
 snapshot(b,"same",{version:bootVersionV1});
 expect(await step(b)).toBe("idle");
 snapshot(b,"lower",{version:bootVersionV1-1});
 expect(await step(b)).toBe("idle");
 expect(snap(b.entry)).toBe(start);
});

test("the boot channel source never names the retirement record",()=>{
 const text=readFileSync(join(sourceDirectory,"🟨️.mjs"),"utf8"),part=text.slice(text.indexOf("export async function bootChannelV1"),text.indexOf("\nconst restartFile"));
 expect(part.length).toBeGreaterThan(500);
 expect(part).not.toContain("retired");
 expect(part).not.toContain("origins");
});

test("the boot loop updates itself from the pin without any worktree code and ends 75 so that the shim starts the new program, while the origin stays retired",async()=>{
 const b=box("loop"),before=retired(b),lines:string[]=[];
 rmSync(b.worktree,{recursive:true,force:true});
 snapshot(b,"loop",{version:bootVersionV1+1});
 const installed=await import(join(b.entry,"boot.mjs")),controller=new AbortController(),code=await installed.runBootV1({entry:b.entry,worktree:b.worktree,moduleRel:moduleRoot,storeRoot:()=>b.store,environment:env(b.entry),limits:{...limitsV1({}),backoffMs:50,backoffMaxMs:100,pollMs:20},args:["run"],say:(line:string)=>lines.push(line)} as never,controller.signal);
 expect(code).toBe(75);
 expect(JSON.parse(readFileSync(join(b.entry,"entry.json"),"utf8")).bootVersion).toBe(bootVersionV1+1);
 expect(lines.join("\n")).toContain("Boot-Stufe endet");
 expect(retired(b)).toEqual(before);
});

test("the language-agnostic vectors of the channel give the verdicts, picks and backoffs of the fixture",()=>{
 const fixture=JSON.parse(readFileSync(join(sourceDirectory,"🧪️tests","🧫️fixtures","🔣️.json"),"utf8")) as {channel:{name:string;expected:unknown}[];channelPick:{name:string;pins:string[];snapshots:{digest:string;createdMs:number;complete:boolean}[];expected:string|null}[];channelBackoff:{attempts:number;expectedMs:number}[]};
 expect(fixture.channel.length).toBeGreaterThan(8);
 for(const row of fixture.channel)expect(bootChannelVerdictV1(row as never),row.name).toEqual(row.expected as never);
 for(const row of fixture.channelPick)expect(bootChannelPickV1(row.pins,row.snapshots),row.name).toBe(row.expected);
 for(const row of fixture.channelBackoff)expect(bootChannelBackoffV1(row.attempts)).toBe(row.expectedMs);
});
