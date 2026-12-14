import {expect,test} from "bun:test";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import {dirname,relative,sep} from "node:path";
import vectors from "./busy-candidates.json" with {type:"json"};

test("a busy largest group does not hide another eligible group",async()=>{
 const validate=new Ajv().compile({type:"object",required:["cases"],properties:{cases:{type:"array",minItems:3,items:{type:"object",required:["name","busy","expectedAttempts","retired"],properties:{name:{type:"string"},busy:{type:"array",items:{type:"string"}},expectedAttempts:{type:"array",items:{type:"string"}},retired:{type:["string","null"]}}}}}});
 expect(validate(vectors)).toBe(true);
 const raw=readFileSync(new URL("../../🟦️.ts",import.meta.url),"utf8"),start=raw.indexOf("async function invalidateGroup("),end=raw.indexOf("/** 🧊️ Commits",start);
 expect(start).toBeGreaterThan(-1);expect(end).toBeGreaterThan(start);
 expect(raw).toContain("invalidateGroup(image,custody,token,protectedSources,busySources)");
 const code=new Bun.Transpiler({loader:"ts"}).transformSync(raw.slice(start,end));
 const db=new Database(":memory:");
 try{for(const scenario of vectors.cases){
  const attempts:string[]=[],root="/cache",group=(id:string)=>root+"/inference/selections/"+id.repeat(64)+"/np",dirs=[group("a"),group("b")],protectedSources=new Set<string>(),busySources=new Set<string>();let retired:string|null=null;
  const ports={closureProof:(token:any)=>token,Map,Set,groupCoordinate:(source:string)=>source.endsWith("/np"),relative,sep,dirname,check:()=>{},schema:{definitions:{RetirementPlan:{properties:{members:{items:{properties:{kind:{enum:["inference"]}}}}}}}},P:{maximumGroupMembers:100},Buffer,namespaceWriter:async(_proof:any,source:string)=>{const id=source.split("/")[2]![0]!;attempts.push(id);if(scenario.busy.includes(id))return false;retired=id;return true;}};
  const run=Function(...Object.keys(ports),code+";return invalidateGroup;")(...Object.values(ports));
  for(let i=0;i<4;i++){const proof={live:true,intents:new Map(),directories:new Map(dirs.map(path=>[path,{}])),rows:new Map(dirs.map((path,index)=>[path+"/x",{path:path+"/x",allocatedBytes:index?10:20,modified:0,hash:"h",kind:"inference"}]))};if(!await run({root}, {}, proof, protectedSources,busySources)||retired)break;}
  const oracle=db.query("select c.id from (select 'a' id,20 n union all select 'b',10) c where not exists (select 1 from json_each(?1) j where j.value=c.id) order by c.n desc limit 1").get(JSON.stringify(scenario.busy)) as {id:string}|null;
  expect(protectedSources.size,scenario.name).toBe(0);expect(attempts,scenario.name).toEqual(scenario.expectedAttempts);expect(retired,scenario.name).toBe((scenario.retired) as never);expect(retired,scenario.name).toBe((oracle?.id??null) as never);
 }}finally{db.close();}
});
