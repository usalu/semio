import {expect,test} from "bun:test";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import {relative,sep} from "node:path";
import {chooseOptionalGroupInvalidationV1,invalidateOptionalGroupsAvoidingBusyV1,type OptionalGroupRowV1,type OptionalNamespaceAcquireV1} from "../../🟦️.ts";
import vectors from "./busy-candidates.json" with {type:"json"};

test("a busy largest group does not hide another eligible group",async()=>{
 const validate=new Ajv().compile({type:"object",required:["cases"],properties:{cases:{type:"array",minItems:3,items:{type:"object",required:["name","busy","expectedAttempts","retired"],properties:{name:{type:"string"},busy:{type:"array",items:{type:"string"}},expectedAttempts:{type:"array",items:{type:"string"}},retired:{type:["string","null"]}}}}}});
 expect(validate(vectors)).toBe(true);
 const db=new Database(":memory:"),root="/cache",group=(id:string)=>root+"/inference/selections/"+id.repeat(64)+"/np",directories=[group("a"),group("b")],rows:OptionalGroupRowV1[]=directories.map((path,index)=>({path:path+"/x",allocatedBytes:index?10:20,modified:0,hash:"h",kind:"inference"})),hooks={check:()=>{},yieldTurn:async()=>{}};
 try{for(const scenario of vectors.cases){
  const attempts:string[]=[],renewals:number[]=[],idOf=(source:string)=>source.split("/")[2]![0]!;const outcome:{retired:string|null}={retired:null};
  const acquire:OptionalNamespaceAcquireV1=async(source,run)=>{attempts.push(idOf(source));return scenario.busy.includes(idOf(source))?{acquired:false}:{acquired:true,value:await run()};};
  const advanced=await invalidateOptionalGroupsAvoidingBusyV1({choose:busy=>chooseOptionalGroupInvalidationV1(root,directories,rows,new Set(),busy,hooks),sourceOf:chosen=>relative(root,chosen.path).split(sep).join("/"),acquire,renew:async()=>{renewals.push(attempts.length);}},async chosen=>{outcome.retired=idOf(relative(root,chosen.path).split(sep).join("/"));return true;});
  expect(advanced,scenario.name).toBe(outcome.retired!==null);expect(renewals.length,scenario.name).toBe(attempts.length-(outcome.retired===null?0:1));
  const oracle=db.query("select c.id from (select 'a' id,20 n union all select 'b',10) c where not exists (select 1 from json_each(?1) j where j.value=c.id) order by c.n desc limit 1").get(JSON.stringify(scenario.busy)) as {id:string}|null;
  expect(attempts,scenario.name).toEqual(scenario.expectedAttempts);expect(outcome.retired,scenario.name).toBe(scenario.retired);expect(outcome.retired,scenario.name).toBe(oracle?.id??null);
 }
 {
  const attempts:string[]=[],asked:number[]=[],busy=new Set<string>();let enough=false;
  const acquire:OptionalNamespaceAcquireV1=async source=>{attempts.push(source.split("/")[2]![0]!);return{acquired:false};};
  const advanced=await invalidateOptionalGroupsAvoidingBusyV1({choose:set=>chooseOptionalGroupInvalidationV1(root,directories,rows,new Set(),set,hooks),sourceOf:chosen=>relative(root,chosen.path).split(sep).join("/"),acquire,stillNeeded:async()=>{asked.push(attempts.length);enough=true;return false;}},async()=>true,busy);
  expect(advanced).toBe(true);expect(enough).toBe(true);expect(attempts).toEqual(["a"]);expect(asked).toEqual([1]);expect(busy.size).toBe(1);
 }
 const incomplete=await chooseOptionalGroupInvalidationV1(root,directories,[{...rows[0]!,hash:undefined}],new Set(),undefined,hooks);expect(incomplete).toBeUndefined();
 const protectedFirst=await chooseOptionalGroupInvalidationV1(root,directories,rows,new Set([relative(root,directories[0]!)]),undefined,hooks);expect(protectedFirst?.path).toBe(directories[1]);
 for(const name of ["foreign.selection.json","record.json.123.tmp"]){
  const excluded=[directories[0]!+"/"+name];
  const choice=await chooseOptionalGroupInvalidationV1(root,directories,rows,new Set(),undefined,hooks,excluded);
  const oracle=db.query("select id from (select 'a' id,20 n union all select 'b',10) where id != ?1 order by n desc limit 1").get("a") as {id:string};
  expect(choice?.path).toBe(group(oracle.id));
 }
 }finally{db.close();}
});
