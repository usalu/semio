import {afterAll,expect,test} from "bun:test";
import {chmodSync,cpSync,existsSync,mkdirSync,mkdtempSync,readdirSync,readFileSync,realpathSync,rmSync,statSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {createHash} from "node:crypto";
import {stageVerifiedArtifactsV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/📤️publication/🟦️.ts";
import {fleetFetchContextV1} from "../../🟦️.ts";
import {syncFleetIdentityV1} from "../../../../../🏗️build/🌐️remote-cache/🛰️fleet/🪪️identity/🟦️.ts";
import {builtArtifactsIdentityV1,builtArtifactsOwnedV1,builtArtifactsInputsV1,builtArtifactsMismatchV1,builtArtifactsTextV1,fleetNodeShareV1,readBuiltArtifactsManifestV1,shareBuiltArtifactsV1,type BuiltArtifactsRequestV1} from "../🟦️.ts";

const ample=async()=>({known:true as const,availableBytes:2**50,totalBytes:undefined,freeInodes:null,source:"reader" as const});
const scratch:string[]=[];
const directory=(label:string)=>{const path=mkdtempSync(join(realpathSync(tmpdir()),`built-artifacts-${label}-`));scratch.push(path);return path;};
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const template=directory("identity");mkdirSync(join(template,".cache","f"),{recursive:true});writeFileSync(join(template,".cache","f","machine.json"),JSON.stringify({version:1,originId:"g1-m01",groupId:"g1",storeRoot:template,key:"k"}));
await syncFleetIdentityV1({root:template});
const machine=(store:string)=>{
 const root=directory("machine");
 mkdirSync(join(root,".cache","f"),{recursive:true});cpSync(join(template,".cache","f","identity"),join(root,".cache","f","identity"),{recursive:true});
 writeFileSync(join(root,".cache","f","machine.json"),JSON.stringify({version:1,originId:"g1-m01",groupId:"g1",storeRoot:store,key:"k"}));
 mkdirSync(join(store,"v1","origins","g1-m01"),{recursive:true});cpSync(join(template,".cache","f","identity","registration.json"),join(store,"v1","origins","g1-m01","fleet-auth.json"));
 const base=join(root,"out");mkdirSync(base,{recursive:true});
 return {root,base,context:fleetFetchContextV1({},root,{storeRoot:store,freeSpace:ample,remote:undefined})};
};
const mirror=(from:string):string=>{const to=directory("store-mirror");cpSync(from,to,{recursive:true});return to;};
const darwin={platform:"darwin",arch:"arm64"};
const closure="a".repeat(64),otherClosure="b".repeat(64);
const request=(m:ReturnType<typeof machine>,patch:Partial<BuiltArtifactsRequestV1>={}):BuiltArtifactsRequestV1=>({kind:"native-repo",name:"repo",sourceClosure:closure,identity:"toolchain-1",base:m.base,artifacts:["repo","release-source.json"],executables:["repo"],context:m.context,host:darwin,say:()=>{},environment:{SEMIO_LANGUAGE:"en"},...patch});
const compile=(m:ReturnType<typeof machine>,counter:{count:number},body="binary-bytes\n")=>async()=>{writeFileSync(join(m.base,"repo"),`#!/bin/sh\n# ${body}`);chmodSync(join(m.base,"repo"),0o755);writeFileSync(join(m.base,"release-source.json"),JSON.stringify({source:closure})+"\n");counter.count++;};
const python=async(code:string,...argv:string[])=>{const child=Bun.spawn(["python3","-I","-c",code,...argv],{stdout:"pipe",stderr:"pipe"}),[out,status,err]=await Promise.all([new Response(child.stdout).text(),child.exited,new Response(child.stderr).text()]);if(status!==0)throw Error(err);return out.trim();};
const records=(store:string)=>{const space=join(store,"v1","fleet","setup");return existsSync(space)?readdirSync(space).filter(name=>name.endsWith(".json")).length:0;};

test("a second machine with its own store root restores the native repo build of the first and compiles nothing; an independent Python digest agrees with the manifest",async()=>{
 const storeOne=directory("store-one"),one=machine(storeOne),counterOne={count:0};
 const first=await shareBuiltArtifactsV1(request(one),compile(one,counterOne));
 expect([first.source,first.published,counterOne.count]).toEqual(["built",true,1]);
 const manifest=(await readBuiltArtifactsManifestV1(one.base))!;
 expect(manifest.sourceClosure).toBe(closure);
 const storeTwo=mirror(storeOne),two=machine(storeTwo),counterTwo={count:0},lines:string[]=[];
 const second=await shareBuiltArtifactsV1(request(two,{say:line=>lines.push(line)}),compile(two,counterTwo));
 expect([second.source,counterTwo.count],"nothing is compiled on the second machine").toEqual(["restored",0]);
 expect(readFileSync(join(two.base,"repo"),"utf8")).toBe(readFileSync(join(one.base,"repo"),"utf8"));
 expect(statSync(join(two.base,"repo")).mode&0o111,"the executable stays executable").not.toBe(0);
 const oracle=JSON.parse(await python("import hashlib,json,sys\nm=json.load(open(sys.argv[1]+'/built-artifacts.json'))\nprint(json.dumps([[a['path'],hashlib.sha256(open(sys.argv[1]+'/'+a['path'],'rb').read()).hexdigest()] for a in m['artifacts']]))",two.base)) as [string,string][];
 expect(oracle).toEqual(manifest.artifacts.map(row=>[row.path,row.sha256]));
 expect(lines.some(line=>line.includes("restored from the fleet"))).toBe(true);
});

test("a changed source closure, toolchain identity or name is a miss; the same machine finds its own matching output present and does not compile",async()=>{
 const store=directory("store"),one=machine(store),counter={count:0};
 await shareBuiltArtifactsV1(request(one),compile(one,counter));
 const again=await shareBuiltArtifactsV1(request(one),compile(one,counter));
 expect([again.source,counter.count]).toEqual(["present",1]);
 for(const [label,patch] of [["closure",{sourceClosure:otherClosure}],["identity",{identity:"toolchain-2"}],["name",{name:"repo-2"}]] as const){
  const m=machine(store),c={count:0},outcome=await shareBuiltArtifactsV1(request(m,patch),compile(m,c));
  expect([label,outcome.source,c.count]).toEqual([label,"built",1]);
 }
 expect(builtArtifactsInputsV1(request(one))).toEqual({kind:"native-repo",name:"repo",sourceClosure:closure,identity:"toolchain-1"});
});

test("an artifact that no longer holds its manifest digest is never trusted: it is rebuilt, and the reason is named",async()=>{
 const store=directory("store"),one=machine(store),counter={count:0};
 await shareBuiltArtifactsV1(request(one),compile(one,counter));
 writeFileSync(join(one.base,"repo"),"tampered");
 expect(await builtArtifactsMismatchV1(request(one))).toBe("repo");
 expect(await builtArtifactsMismatchV1(request(one,{sourceClosure:otherClosure}))).toBe("source-closure");
 expect(await builtArtifactsMismatchV1(request(one,{artifacts:["repo"]}))).toBe("artifacts");
 const outcome=await shareBuiltArtifactsV1(request(one),compile(one,counter));
 expect([outcome.source,counter.count],"the fleet repairs it, nothing is compiled").toEqual(["restored",1]);
 expect(readFileSync(join(one.base,"repo"),"utf8")).not.toBe("tampered");
 expect(await builtArtifactsMismatchV1(request(one))).toBeUndefined();
 expect(builtArtifactsTextV1("mismatch",{name:"repo",reason:"repo"},{SEMIO_LANGUAGE:"de"})).toContain("passen nicht");
});

test("release node members travel by phase key: the second store root restores them, a restore of an unknown key places and publishes nothing even over stale local files",async()=>{
 const storeOne=directory("store-one"),one=machine(storeOne),share=fleetNodeShareV1(one.context,{host:darwin,environment:{SEMIO_LANGUAGE:"en"}}),key="c".repeat(64),members=["browser/release/flow"];
 mkdirSync(join(one.base,"browser","release","flow"),{recursive:true});writeFileSync(join(one.base,"browser","release","flow","a.wasm"),"wasm-a");writeFileSync(join(one.base,"browser","release","flow","b.js"),"js-b");
 expect(await share.offer("flow-wasm",key,members,one.base)).toBe(true);
 const storeTwo=mirror(storeOne),two=machine(storeTwo),shareTwo=fleetNodeShareV1(two.context,{host:darwin}),before=records(storeTwo);
 expect(await shareTwo.restore("flow-wasm",key,members,two.base)).toBe(true);
 expect(readFileSync(join(two.base,"browser","release","flow","a.wasm"),"utf8")).toBe("wasm-a");
 expect(readFileSync(join(two.base,"browser","release","flow","b.js"),"utf8")).toBe("js-b");
 const three=machine(storeTwo),shareThree=fleetNodeShareV1(three.context,{host:darwin});
 mkdirSync(join(three.base,"browser","release","flow"),{recursive:true});writeFileSync(join(three.base,"browser","release","flow","stale.txt"),"stale");
 expect(await shareThree.restore("flow-wasm","d".repeat(64),members,three.base)).toBe(false);
 expect(records(storeTwo),"a restore of an unknown key publishes nothing").toBe(before);
 expect(readFileSync(join(three.base,"browser","release","flow","stale.txt"),"utf8")).toBe("stale");
 expect(await shareThree.restore("flow-wasm",key,members,three.base)).toBe(true);
 expect(existsSync(join(three.base,"browser","release","flow","stale.txt")),"a restore replaces the member as a whole").toBe(false);
});

test("the toolchain identity is the digest of the listed compiler inputs in order, equal on every machine that holds equal files; Python computes the same digest",async()=>{
 const root=directory("identity-files");mkdirSync(join(root,".cargo"),{recursive:true});
 writeFileSync(join(root,"rust-toolchain.toml"),"[toolchain]\nchannel = \"nightly-2026-07-20\"\n");
 const files=["rust-toolchain.toml",".cargo/config.toml"],before=builtArtifactsIdentityV1(root,files);
 expect(before).toBe(await python("import hashlib,json,os,sys\nr=sys.argv[1]\nprint(hashlib.sha256(json.dumps([[f,hashlib.sha256(open(os.path.join(r,f),'rb').read()).hexdigest() if os.path.exists(os.path.join(r,f)) else 'absent'] for f in sys.argv[2:]],separators=(',',':')).encode()).hexdigest())",root,...files));
 writeFileSync(join(root,".cargo","config.toml"),"[build]\n");
 expect(builtArtifactsIdentityV1(root,files)).not.toBe(before);
 expect(builtArtifactsIdentityV1(root,[...files].reverse())).not.toBe(builtArtifactsIdentityV1(root,files));
});

const owner="repo:native:release",sha=(path:string)=>createHash("sha256").update(readFileSync(path)).digest("hex");
const owned=(m:ReturnType<typeof machine>)=>request(m,{publication:{owner,leaseDirectory:m.root}});
const release=(m:ReturnType<typeof machine>,counter:{count:number},body="binary-bytes\n")=>async()=>{
 const scratch=directory("release"),binary=join(scratch,"repo"),receipt=join(scratch,"release-source.json");
 writeFileSync(binary,`#!/bin/sh\n# ${body}`);chmodSync(binary,0o755);writeFileSync(receipt,JSON.stringify({source:closure})+"\n");
 await stageVerifiedArtifactsV1(m.base,owner,new Map([["repo",binary],["release-source.json",receipt]]),new Map([["repo",sha(binary)],["release-source.json",sha(receipt)]]),{leaseDirectory:m.root});counter.count++;
};
const marker=async(base:string)=>JSON.parse(await python("import json,sys\nprint(json.dumps(json.load(open(sys.argv[1]+'/.semio-artifact.json'))))",base)) as {owner:string;files:string[]};

test("a folder built by the release install and a folder restored from the fleet are both owned by the release publication and republishable by it, whichever came first",async()=>{
 const storeOne=directory("store-one"),one=machine(storeOne),counterOne={count:0};
 expect((await shareBuiltArtifactsV1(owned(one),release(one,counterOne))).source).toBe("built");
 const first=await marker(one.base);
 expect([first.owner,[...first.files].sort()],"the built-artifacts manifest is a file of the publication").toEqual([owner,["built-artifacts.json","release-source.json","repo"]]);
 const two=machine(mirror(storeOne)),counterTwo={count:0};
 expect([(await shareBuiltArtifactsV1(owned(two),release(two,counterTwo))).source,counterTwo.count]).toEqual(["restored",0]);
 const second=await marker(two.base);
 expect([second.owner,[...second.files].sort()],"a restored folder carries the same ownership marker").toEqual([owner,["built-artifacts.json","release-source.json","repo"]]);
 expect(await builtArtifactsOwnedV1(two.base,owner,["repo","release-source.json"])).toBe(true);
 expect(statSync(join(two.base,"repo")).mode&0o111,"the restored executable stays executable").not.toBe(0);
 const again={count:0};await release(two,again)();
 writeFileSync(join(one.base,"repo"),"tampered");
 expect([(await shareBuiltArtifactsV1(owned(one),release(one,counterOne))).source,counterOne.count],"a tampered owned folder is repaired from the fleet").toEqual(["restored",1]);
 expect((await marker(one.base)).owner).toBe(owner);
 await release(one,again)();
 expect(readFileSync(join(one.base,"repo"),"utf8")).toContain("binary-bytes");
});

test("an unmarked folder holding a restored build, as an earlier raw restore left it, is not present: the next share owns it",async()=>{
 const storeOne=directory("store-one"),one=machine(storeOne),counter={count:0};
 await shareBuiltArtifactsV1(owned(one),release(one,counter));
 const two=machine(mirror(storeOne));
 for(const name of ["repo","release-source.json","built-artifacts.json"])cpSync(join(one.base,name),join(two.base,name));
 expect(await builtArtifactsOwnedV1(two.base,owner,["repo","release-source.json"])).toBe(false);
 const outcome=await shareBuiltArtifactsV1(owned(two),release(two,counter));
 expect(await builtArtifactsOwnedV1(two.base,owner,["repo","release-source.json"]),outcome.source).toBe(true);
 await release(two,counter)();
});
