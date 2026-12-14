/** 🧪️ Runs the language-agnostic fixture of the native replica verbs against the TypeScript command (the other engine of the same cases), validates it with Ajv and reads every time vector with the runtime's own `Date.parse` as third-party oracle.
 * @see ../🧬️schema/🔣️.json
 * @see ./🦀️.rs */
import {afterAll,expect,test} from "bun:test";
import Ajv from "ajv";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import fixture from "./🔣️.json" with {type:"json"};
import {classifyV1,reasonV1} from "../../../../../🤝️shared-worktree/🔁️replica/🧲️adopt/🟦️.ts";
import {runReplicaCommandV1} from "../../../../../🤝️shared-worktree/🔁️replica/⌨️command/🟦️.ts";

type Case=(typeof fixture.cases)[number];
const scratch:string[]=[];
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});

const contained=(expected:unknown,actual:unknown):boolean=>{
 if(expected!==null&&typeof expected==="object"&&!Array.isArray(expected))return actual!==null&&typeof actual==="object"&&Object.entries(expected).every(([key,value])=>contained(value,(actual as Record<string,unknown>)[key]));
 if(Array.isArray(expected))return Array.isArray(actual)&&expected.every(value=>actual.some(found=>contained(value,found)));
 return expected===actual;
};

test("the fixture follows its schema",()=>{
 const validate=new Ajv({strict:false}).compile({...schema,$ref:"#/definitions/Fixture"});
 expect(validate(fixture),JSON.stringify(validate.errors)).toBe(true);
});

for(const row of fixture.cases.filter(item=>item.engines.includes("typescript")))test(row.name,async()=>{
 const worktree=mkdtempSync(join(tmpdir(),"replica-verbs-")),place=(text:string)=>text.replaceAll("$worktree",worktree);
 scratch.push(worktree);
 for(const file of row.files){const target=join(worktree,...file.path.split("/"));mkdirSync(dirname(target),{recursive:true});writeFileSync(target,place(file.text));}
 const notice:string[]=[],out:string[]=[];
 let exit=-1,thrown="";
 try{exit=(await runReplicaCommandV1(row.args.map(place),{root:worktree,environment:(row as Case&{environment?:Record<string,string>}).environment??{},signal:new AbortController().signal,write:line=>{out.push(line);},notice:line=>{notice.push(line);}})).exitCode;}
 catch(error){thrown=(error as Error).message;}
 expect(thrown!=="","thrown").toBe((row as Case&{thrown?:boolean}).thrown===true);
 if(thrown==="")expect(exit).toBe(row.exit);
 const seen=[...notice,thrown].join("\n");
 for(const line of row.notice)expect(seen).toContain(line);
 for(const want of row.out)expect(out.some(line=>typeof want==="string"?line.includes(want):contained(want,JSON.parse(line)))).toBe(true);
 for(const after of row.after){
  const file=join(worktree,...after.path.split("/"));
  if(after.json===null){expect(existsSync(file)).toBe(false);continue;}
  expect(contained(after.json,JSON.parse(readFileSync(file,"utf8")))).toBe(true);
 }
},60_000);

test("every row of the classification table is decided as declared",()=>{
 for(const row of fixture.classes){
  const evidence=row.evidence??undefined,remote=row.remote??undefined,category=classifyV1((row.local??undefined) as never,remote as never,evidence as never);
  expect(category??null,row.name).toBe(row.category as never);
  expect(reasonV1(category,remote as never,evidence as never)??null,row.name).toBe(row.reason as never);
 }
});

test("every time vector reads as the runtime's Date.parse reads it",()=>{
 for(const row of fixture.times){
  const parsed=/^[0-9]+$/u.test(row.text)?Number(row.text):Date.parse(row.text);
  expect(Number.isSafeInteger(parsed)&&parsed>=0?parsed:null,row.text).toBe(row.ms);
 }
});
