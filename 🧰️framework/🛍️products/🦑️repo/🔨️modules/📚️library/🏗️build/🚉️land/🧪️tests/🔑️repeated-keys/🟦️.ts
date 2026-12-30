/** 🔑️ Law: a landing refuses a JSON file it writes in which one object names a key twice, a merge of two sides that each hold the key once never makes one, and no JSON file of the landing itself does.
 * @see ../../🔑️repeated-keys/🟦️.ts */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdirSync,mkdtempSync,readFileSync,readdirSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {landBaseProblemsV1,landChangesetV1,landHashV1,landRebaseV1,readLandPolicyV1,type LandChangesetV1} from "../../🟦️.ts";
import {landRunGatesV1} from "../../🔬️gates/🟦️.ts";
import {landRepeatedKeysV1} from "../../🔑️repeated-keys/🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

const encode=(text:string):Uint8Array=>new TextEncoder().encode(text),policy=readLandPolicyV1(),limits={...policy,overlay:{...policy.overlay,roots:["lib"]},gates:{...policy.gates,affected:false}};
const write=(file:string,text:string):void=>{mkdirSync(dirname(file),{recursive:true});writeFileSync(file,text);};
const scratch=async(run:(directory:string)=>void|Promise<void>):Promise<void>=>{const directory=mkdtempSync(join(tmpdir(),"semio-repeated-keys-"));try{await run(directory);}finally{rmSync(directory,{recursive:true,force:true});}};

for(const row of fixture.cases)test(row.name,()=>{expect(landRepeatedKeysV1(row.text).map(found=>[found.key,found.first,found.line])).toEqual(row.repeated as [string,number,number][]);});

test("the independent oracle names the same keys",()=>{
 const oracle=spawnSync(process.platform==="win32"?"python":"python3",["-I",join(import.meta.dir,"🐍️.py")],{encoding:"utf8"});
 expect(oracle.status,oracle.stderr).toBe(0);
 expect(JSON.parse(oracle.stdout)).toEqual(fixture.cases.map(row=>row.repeated.map(found=>found[0]).sort()));
});

test("the landing refuses a written file with a repeated key in both languages and names both lines",()=>scratch(async directory=>{
 const landing=async(text:string,language:"en"|"de")=>{
  const written={"lib/a.json":text};
  for(const tree of ["live","overlay"])write(join(directory,tree,"lib/a.json"),tree==="live"?"{}":text);
  const changeset:LandChangesetV1={stage:{version:1,id:"s",lane:"T1",title:"t",bases:{},deletes:[]},entries:Object.keys(written).map(path=>({path,op:"write" as const,base:null,after:"1".repeat(64),area:"none"})),bytes:new Map(Object.entries(written).map(([path,content])=>[path,encode(content)]))};
  const rows=await landRunGatesV1({root:join(directory,"live"),overlay:join(directory,"overlay"),cacheDirectory:join(directory,"cache"),changeset,language,bench:false},{typecheck:async()=>({passed:true,lines:[]}),tests:async()=>({passed:true,lines:[]}),notice:()=>{},now:()=>0},limits);
  return rows.find(row=>row.id==="dangling-imports")!;
 };
 for(const [language,word] of [["en","twice"],["de","zweimal"]] as const){
  const red=await landing("{\n \"k\": 1,\n \"k\": 1\n}",language);
  expect(red.status).toBe("failed");expect(red.detail.join()).toContain(word);expect(red.detail.join()).toMatch(/lib\/a\.json.* 2 .* 3/u);
  expect((await landing("{\n \"k\": 1\n}",language)).status).toBe("passed");
 }
}));

test("two sides that add the same key at different places are a conflict, not a file with the key twice",()=>scratch(directory=>{
 const rows=Array.from({length:12},(_,at)=>` "k${at}": ${at}`),text=(lines:readonly string[])=>"{\n"+lines.join(",\n")+"\n}\n",base=text(rows),ours=text([rows[0]!," \"added\": 1",...rows.slice(1)]),theirs=text([...rows.slice(0,10)," \"added\": 1",...rows.slice(10)]);
 const judge=(live:string)=>{
  const root=join(directory,"live"),stage=join(directory,"stage"),sha=landHashV1(encode(base));
  write(join(root,"lib/a.json"),live);write(join(stage,"tree/lib/a.json"),ours);write(join(stage,"base",sha),base);
  write(join(stage,"stage.json"),JSON.stringify({version:1,id:"s1",lane:"T1",title:"t",bases:{"lib/a.json":sha},deletes:[]}));
  const changeset=landChangesetV1(stage,limits);
  return landRebaseV1(root,stage,changeset,landBaseProblemsV1(root,changeset),undefined,undefined,{keep:join(directory,"kept")});
 };
 const twice=judge(theirs);
 expect([twice.merged,twice.remaining.map(row=>row.path)]).toEqual([[],["lib/a.json"]]);
 const fine=judge(theirs.replace("added","other"));
 expect([fine.merged,fine.remaining]).toEqual([["lib/a.json"],[]]);
}));

test("no JSON file of the landing names a key twice",()=>{
 const root=join(import.meta.dir,"../.."),files=readdirSync(root,{recursive:true,encoding:"utf8"}).filter(path=>path.endsWith(".json"));
 expect(files.length).toBeGreaterThan(20);
 expect(files.flatMap(path=>landRepeatedKeysV1(readFileSync(join(root,path),"utf8")).map(row=>path+" "+row.key))).toEqual([]);
});
