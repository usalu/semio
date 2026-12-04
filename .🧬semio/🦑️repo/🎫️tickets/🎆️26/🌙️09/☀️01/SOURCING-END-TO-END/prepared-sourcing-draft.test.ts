import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import ts from "typescript";
import fixture from "./prepared-sourcing-cases.json" with {type:"json"};
import {playgroundComponentPassesV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🎮️playground/🧮️passes/🟦️.ts";

function proposed():string{
 const lines=readFileSync(new URL("./prepared-sourcing-boot.patch",import.meta.url),"utf8").split("--- /dev/null\n")[0]!.split("\n"),path=lines[0]!.slice(6),source=readFileSync(path,"utf8").split("\n"),out:string[]=[];let pos=0,i=2;
 while(i<lines.length&&lines[i]!.startsWith("@@")){
  const match=/^@@ -(\d+)(?:,\d+)? \+\d+(?:,\d+)? @@/.exec(lines[i]!)!,start=Number(match[1])-1;out.push(...source.slice(pos,start));pos=start;i++;
  while(i<lines.length&&!lines[i]!.startsWith("@@")){
   const line=lines[i++]!;if(!line&&i===lines.length)break;const mark=line[0],value=line.slice(1);
   if(mark===" "||mark==="-"){if(source[pos++]!==value)throw Error(`Patch drift ${path}`);}
   if(mark===" "||mark==="+")out.push(value);
  }
 }
 return [...out,...source.slice(pos)].join("\n");
}
const source=proposed(),file=ts.createSourceFile("prepared.ts",source,ts.ScriptTarget.Latest,true),node=file.statements.find(value=>ts.isFunctionDeclaration(value)&&value.name?.text==="buildPreparedSourcingBootV1");
if(!node)throw Error("Prepared singleton helper required");
const code=ts.transpileModule(node.getText(file)+";return buildPreparedSourcingBootV1;",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
function harness(options:{fail?:number;abort?:number;badPlan?:number;widePlan?:number;failProof?:number;failedOutcome?:boolean;badStage?:boolean}={}){
 const events:string[]=[],invocation={},proof={},controller=new AbortController(),control={signal:controller.signal},boot=new Set(fixture.ids);let plans=0,builds=0,proofs=0;
 const bindings={playgroundComponentPassesV1,requirePreparedComponentCutPlanV1:(p:any,i:any,c:any,selected:Set<string>)=>{expect([p,i,c]).toEqual([proof,invocation,control]);events.push("plan:"+[...selected][0]);const index=plans++;return{passes:index===options.badPlan?[]:[{packages:index===options.widePlan?[{name:"one"},{name:"two"}]:[{name:"one"}]}]};},requirePreparedComponentCutV1:(p:any,i:any,c:any)=>{expect([p,i,c]).toEqual([proof,invocation,control]);events.push("proof");if(proofs++===options.failProof)throw Error("proof failed");},repositoryCargoNetworkV1:()=>({}),buildComponentClosureV1:async(_w:any,ids:Set<string>,o:any)=>{const index=builds++;expect([o.invocation,o.control,o.preparedCut]).toEqual([invocation,control,proof]);events.push("start:"+[...ids][0]);await Promise.resolve();if(index===options.fail)throw Error("build failed");if(index===options.abort)controller.abort();events.push("end:"+[...ids][0]);return{failed:options.failedOutcome&&index===0?[{}]:[],staged:options.badStage&&index===0?[]:["component"]};}};
 const run=new Function(...Object.keys(bindings),code)(...Object.values(bindings));return{events,run:()=>run("/repo",invocation,control,proof,boot,fixture.host)};
}
test("prepared Sourcing singleton drivers validate the complete plan and await completion",async()=>{
 expect(new Ajv({strict:true}).validate({type:"object",additionalProperties:false,required:["version","host","ids","order"],properties:{version:{const:1},host:{type:"string"},ids:{type:"array",uniqueItems:true,items:{type:"string"}},order:{type:"array",uniqueItems:true,items:{type:"string"}}}},fixture)).toBe(true);
 const db=new Database(":memory:");try{const rows=db.query("select value id from json_each(?1) order by value != ?2, cast(key as integer)").all(JSON.stringify(fixture.ids),fixture.host) as {id:string}[];expect(rows.map(row=>row.id)).toEqual(fixture.order);}finally{db.close();}
 const h=harness();await h.run();expect(h.events).toEqual([...fixture.order.map(id=>"plan:"+id),...fixture.order.flatMap(id=>["proof","start:"+id,"end:"+id,"proof"])]);
});
test("an invalid singleton plan prevents every build",async()=>{for(let i=0;i<4;i++)for(const type of ["badPlan","widePlan"] as const){const h=harness({[type]:i});await expect(h.run()).rejects.toThrow();expect(h.events.some(row=>row.startsWith("start:"))).toBe(false);}});
test("failure, cancellation or incomplete output stops later drivers",async()=>{
 for(let i=0;i<4;i++)for(const type of ["fail","abort"] as const){const h=harness({[type]:i});await expect(h.run()).rejects.toThrow();expect(h.events.filter(row=>row.startsWith("start:")).length).toBe(i+1);}
 for(const options of [{failedOutcome:true},{badStage:true}]){const h=harness(options);await expect(h.run()).rejects.toThrow();expect(h.events.filter(row=>row.startsWith("start:")).length).toBe(1);}
});

test("proof failure stops before another driver",async()=>{for(let i=0;i<8;i++){const h=harness({failProof:i});await expect(h.run()).rejects.toThrow();expect(h.events.filter(row=>row.startsWith("start:")).length).toBe(Math.floor((i+1)/2));}});
