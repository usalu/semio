import {afterAll,expect,spyOn,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {createHash} from "node:crypto";
import * as fs from "node:fs/promises";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {casHolderEntriesV1,type CasHolderV1} from "../../🟦️.ts";

/** 👭️ Contract: the entries of a holder come in the order of their names, as an independent reader finds them, although a few files are read side by side; never more than that few, and an abort ends it. */
const artifacts=process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir();mkdirSync(artifacts,{recursive:true});
const base=mkdtempSync(join(artifacts,"cas-holders-side-"));afterAll(()=>rmSync(base,{recursive:true,force:true}));
const sha=(text:string):string=>createHash("sha256").update(text).digest("hex"),files=300;
for(let index=0;index<files;index++){
 const key=sha("key"+index),path=join(base,key.slice(0,2),key,index%3===0?"a.json":"b.json");mkdirSync(dirname(path),{recursive:true});
 writeFileSync(path,index%50===7?"{damaged":JSON.stringify({outputs:[{sha256:sha("output"+index)},{sha256:"no digest"}],stdout:sha("text"+index%9)}));
}
writeFileSync(join(base,".hidden.json"),"{}");writeFileSync(join(base,"note.txt"),"no entry");writeFileSync(join(base,"ab.json"),JSON.stringify({outputs:[],stdout:sha("top")}));
const holder={version:1,holder:"side",kind:"other",root:base,renewedAtMs:0,expiresAtMs:Number.MAX_SAFE_INTEGER,indexes:[{directory:base,references:["outputs.*.sha256","stdout"]}],evictionLog:join(base,"log")} as unknown as CasHolderV1;

test("the entries, their digests and their order are those of an independent reader",async()=>{
 const seen:[string,readonly string[]][]=[];for await(const entry of casHolderEntriesV1(holder))seen.push([entry.file,entry.digests]);
 const run=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py"),base],{encoding:"utf8"});expect(run.stderr).toBe("");
 expect(seen).toEqual(JSON.parse(run.stdout));expect(seen.length).toBe(files-6+1);
});

test("slow files are read side by side, at most sixteen at a time",async()=>{
 const real=fs.readFile;let open=0,most=0;
 const spy=spyOn(fs,"readFile").mockImplementation((async(...args:Parameters<typeof real>)=>{open++;most=Math.max(most,open);await Bun.sleep(1+open%5);try{return await real(...args);}finally{open--;}}) as unknown as typeof real);
 let count=0;try{for await(const entry of casHolderEntriesV1(holder)){count++;expect(entry.file).toContain(base);}}finally{spy.mockRestore();}
 expect([count,most]).toEqual([files-6+1,16]);
});

test("an entry that left meanwhile holds nothing, but one that cannot be read ends the reading, so that nothing it holds is given away",async()=>{
 const {readdir,readFile}=fs,all=files-6+1,fail=(code:string)=>Object.assign(Error(code),{code});
 for(const [target,code,outcome] of [["file","ENOENT",all-1],["file","EMFILE","EMFILE"],["file","EIO","EIO"],["folder","ENOENT","fewer"],["folder","EMFILE","EMFILE"]] as const){
  const victim=sha("key60"),file=spyOn(fs,"readFile").mockImplementation((async(...args:Parameters<typeof readFile>)=>{if(target==="file"&&String(args[0]).includes(victim))throw fail(code);return readFile(...args);}) as unknown as typeof readFile),folder=spyOn(fs,"readdir").mockImplementation((async(...args:Parameters<typeof readdir>)=>{if(target==="folder"&&String(args[0]).endsWith(victim))throw fail(code);return readdir(...args);}) as unknown as typeof readdir);
  let seen=0,error="";try{for await(const _ of casHolderEntriesV1(holder))seen++;}catch(problem){error=(problem as Error).message;}finally{file.mockRestore();folder.mockRestore();}
  expect([target,code,outcome==="fewer"||typeof outcome==="number"?seen:error]).toEqual([target,code,outcome==="fewer"?all-1:outcome]);
 }
});

test("an abort and a reader that stops early end the reading with nothing left open",async()=>{
 const stop=new AbortController();let seen=0;
 await expect((async()=>{for await(const _ of casHolderEntriesV1(holder,stop.signal))if(++seen===20)stop.abort(Error("enough"));})()).rejects.toThrow("enough");expect(seen).toBe(20);
 const real=fs.readFile;let open=0;const spy=spyOn(fs,"readFile").mockImplementation((async(...args:Parameters<typeof real>)=>{open++;await Bun.sleep(5);try{return await real(...args);}finally{open--;}}) as unknown as typeof real);
 try{for await(const _ of casHolderEntriesV1(holder))break;expect(open).toBe(0);}finally{spy.mockRestore();}
});
