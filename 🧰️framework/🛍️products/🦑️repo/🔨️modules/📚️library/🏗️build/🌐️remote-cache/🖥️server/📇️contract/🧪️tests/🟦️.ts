import {afterAll,expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {testPythonV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import unitCache from "../../../../../⚡️caching/🦀️cargo/🗃️unit-cache/🧬️schema/🔣️.json" with {type:"json"};
import {startRemoteCacheServerV1} from "../../🟦️.ts";
import {outdatedContractV1,outputContractDigestV1} from "../🟦️.ts";
import vectors from "./🔣️.json" with {type:"json"};

const scratch:string[]=[],python=testPythonV1();
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
type Case=Readonly<{name:string;current:number;named?:number;digest?:string;outdated:number|null}>;
const digestOf=(row:Case):string|undefined=>row.named===undefined?row.digest:outputContractDigestV1(row.named),manifestOf=(digest:string|undefined)=>({version:1,...digest===undefined?{}:{keyComponents:{components:{determinism:digest}}}});

test("a result is outdated from two versions behind on; unknown, missing and newer versions never are",()=>{
 for(const row of vectors.cases as readonly Case[])expect({name:row.name,outdated:outdatedContractV1(manifestOf(digestOf(row)),row.current)??null}).toEqual({name:row.name,outdated:row.outdated});
 for(const manifest of [undefined,null,"text",[],{keyComponents:null},{keyComponents:{components:{determinism:5}}}])expect(outdatedContractV1(manifest,5)).toBeUndefined();
});

test.skipIf(!python)("the verdicts equal an independent Python model",()=>{
 const cases=(vectors.cases as readonly Case[]).map(row=>({current:row.current,digest:digestOf(row)??null})),run=Bun.spawnSync([python!,"-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"../🧬️schema/🔣️.json")],{stdin:new TextEncoder().encode(JSON.stringify({cases})),stdout:"pipe",stderr:"pipe"});
 expect(new TextDecoder().decode(run.stderr)).toBe("");
 expect(cases.map(row=>outdatedContractV1(manifestOf(row.digest??undefined),row.current)??null)).toEqual(JSON.parse(new TextDecoder().decode(run.stdout)));
});

test("the digest is the one the unit cache writes for the version of its policy",()=>{
 const version=Number((unitCache as never as {definitions:{Policy:{const:{key:{outputDeterminism:{version:string}}}}}}).definitions.Policy.const.key.outputDeterminism.version);
 expect(outputContractDigestV1(version)).toBe(createHash("sha256").update(JSON.stringify(String(version))).digest("hex").slice(0,16));
});

const field=(number:number,bytes:Uint8Array):Uint8Array=>Buffer.concat([Buffer.from([number<<3|2,...bytes.length<128?[bytes.length]:[bytes.length&127|128,bytes.length>>7]]),bytes]);
test("the server refuses the write of an outdated unit with 422 in both languages, counts it, and stores and serves every other one",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"rcache-contract-"));scratch.push(directory);const lines:string[]=[];
 const server=await startRemoteCacheServerV1({directory,host:"127.0.0.1",port:0,maximumBytes:2**26,maximumEntryBytes:2**24,maximumAgeDays:30,defaultInstance:"main",tokens:{},outputContract:{current:5},report:line=>{lines.push(line);}}),url=server.url.replace(/\/$/u,"");
 try{
  let refused=0;
  for(const row of vectors.cases as readonly Case[]){
   if(row.current!==5)continue;
   const bytes=Buffer.from(JSON.stringify({...manifestOf(digestOf(row)),name:row.name})),hash=createHash("sha256").update(bytes).digest("hex"),key=createHash("sha256").update(row.name).digest("hex");
   expect((await fetch(`${url}/main/cas/${hash}`,{method:"PUT",body:bytes})).status).toBe(200);
   const action=field(2,Buffer.concat([field(1,Buffer.from("unit.json")),field(2,Buffer.concat([field(1,Buffer.from(hash)),Buffer.from([16,...bytes.length<128?[bytes.length]:[bytes.length&127|128,bytes.length>>7]])]))])),answer=await fetch(`${url}/main/ac/${key}`,{method:"PUT",body:action as never}),text=await answer.text();
   expect({name:row.name,status:answer.status}).toEqual({name:row.name,status:row.outdated===null?200:422});
   if(row.outdated!==null){refused++;expect(text).toMatch(new RegExp(`version ${row.outdated}, the current one is 5.* / .*Version ${row.outdated} des Ausgabevertrags`,"u"));}
   expect((await fetch(`${url}/main/ac/${key}`)).status).toBe(row.outdated===null?200:404);
  }
  expect(refused).toBe(2);
  const status=await (await fetch(url+"/status")).json() as {session:{ac:Record<string,number>}};
  expect(status.session.ac["rejected-outdated"]).toBe(refused);expect(status.session.ac.rejected).toBe(refused);
  expect(lines.some(line=>line.includes("outdated output contract")&&line.includes("veraltetem Ausgabevertrag"))).toBe(true);
 }finally{await server.stop();}
});
