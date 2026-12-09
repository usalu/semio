import {pathToFileURL} from "node:url";
import {chmodSync,existsSync,mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {join,resolve} from "node:path";
const {createReadyPortsV1,emptyReadyStateV1,READY_POLICY_V1:policy}=await import(pathToFileURL(resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🟦️.ts")).href);
import {fileURLToPath} from "node:url";
import assert from "node:assert/strict";

const cases=JSON.parse(readFileSync(new URL("./ready-unrelated-completion.json",import.meta.url),"utf8"));
const stage=(name,input)=>({name,kind:"repo",arguments:[name],timeoutMilliseconds:60000,inputs:[input],bootstrapInput:false});
const stages=[stage("native","native-input"),stage("repo-mcp","physical-input"),stage("workspace","later-input")];
const wait=async check=>{const end=performance.now()+5000;while(!check()&&performance.now()<end)await Bun.sleep(20);assert.ok(check(),"bounded fixture wait");};
for(const row of cases){
 const base=mkdtempSync(fileURLToPath(new URL("./🗑️generated/completion-",import.meta.url))),root=join(base,"r"),home=join(base,"h"),ready=join(root,...policy.directory),running=join(ready,policy.inflightName),repo=join(home,".local","bin","repo"),runs=join(root,"runs"),stop=join(root,"exit");
 try{
  mkdirSync(root);mkdirSync(join(home,".local","bin"),{recursive:true});for(const name of ["native-input","physical-input","later-input","unrelated-input"])writeFileSync(join(root,name),"original");
  writeFileSync(repo,'#!/bin/sh\n[ "$1" = "--version" ] && { echo "repo launcher 999.0.0"; exit 0; }\necho "$*" >> runs\nif [ "$1" = repo-mcp ]; then while [ ! -f exit ]; do sleep 0.05; done; fi\nexit 0\n');chmodSync(repo,0o755);
  const ports=()=>createReadyPortsV1({root,home,environment:{},origin:"fixture",group:undefined,stages,say:()=>{}}),first=await ports(),digests=(await first.digests()).stages;
  first.state.write({...emptyReadyStateV1(),stages:{native:{digest:digests[0].digest,doneMs:1}}});
  const launch=async(p,s,signal=new AbortController().signal)=>{assert.equal(p.lease.acquire(),"own");try{return await p.run(s,{signal,jobs:1,onLine:()=>{}});}finally{p.lease.release();}};
  const abort=new AbortController(),pending=launch(first,stages[1],abort.signal);await wait(()=>existsSync(running)&&existsSync(runs));
  const flight=JSON.parse(readFileSync(running,"utf8"));assert.ok(flight.launch?.digest);abort.abort();assert.equal((await pending).detached,true);
  writeFileSync(join(root,row.changed),"changed");writeFileSync(stop,"");await wait(()=>existsSync(flight.exitFile));
  const next=await ports(),result=await launch(next,stages[0]);assert.equal(result.stage,"repo-mcp");assert.equal(result.exit,0);assert.equal(result.attribution,row.expected,row.name);
  assert.equal(first.state.read().stages["repo-mcp"]!==undefined,row.expected==="applied");assert.equal(readFileSync(runs,"utf8"),"repo-mcp\n");
  console.log(`${row.name}: ${result.attribution}`);
 }finally{rmSync(base,{recursive:true,force:true});}
}
