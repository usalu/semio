import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import ts from "typescript";

const ticket=resolve(process.cwd(),".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️01/SOURCING-END-TO-END"),base=readFileSync(ticket+"/prepared-sourcing-boot.patch","utf8"),update=readFileSync(ticket+"/sourcing-prepared-completion-activation.patch","utf8"),start=base.indexOf("+async function buildPreparedSourcingBootV1"),end=base.indexOf("\n+}\n",start);
if(start<0||end<0)throw Error("Candidate boot helper missing");
let source=base.slice(start,end+3).split("\n").map(line=>line.slice(1)).join("\n");
for(const hunk of update.split("\n@@ ").slice(1)){
 if(hunk.includes("--- a/"))break;
 const rows=hunk.split("\n");for(let i=0;i<rows.length;i++)if(rows[i]!.startsWith("-")){const removed:string[]=[],added:string[]=[];while(rows[i]?.startsWith("-"))removed.push(rows[i++]!.slice(1));while(rows[i]?.startsWith("+"))added.push(rows[i++]!.slice(1));i--;const old=removed.join("\n");if(old&&source.includes(old))source=source.replace(old,added.join("\n"));}
}
const returned=update.split("\n").find(line=>line.startsWith("+ return Object.freeze(completions)"));if(!returned)throw Error("Candidate completion return missing");source=source.replace(/\n}$/,`\n${returned.slice(1)}\n}`);
if(!source.includes("buildPreparedBrowserClosureV1")||!source.includes("return Object.freeze(completions)"))throw Error("Completion candidate did not apply to boot helper");
const code=ts.transpileModule(source+";return buildPreparedSourcingBootV1",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText,ids=["sourcing","sourcing-module-beams","sourcing-module-slabs","sourcing-module-windows"];

function harness(options:{invalidPlan?:number;fail?:number;abort?:number;failed?:number;staged?:number;missing?:number;extra?:number}={}){
 const events:string[]=[],tokens=ids.map(id=>Object.freeze({id})),proof={},invocation={},controller=new AbortController(),control={signal:controller.signal};let planned=0,built=0;
 const bindings={playgroundComponentPassesV1:()=>ids.map(id=>({selected:new Set([id])})),requirePreparedComponentCutPlanV1:(_p:any,_i:any,_c:any,selected:Set<string>)=>{events.push("plan:"+[...selected][0]);return{passes:planned++===options.invalidPlan?[]:[{packages:[{}]}]};},requirePreparedComponentCutV1:()=>{events.push("proof");},repositoryCargoNetworkV1:()=>({}),buildPreparedBrowserClosureV1:async(_w:any,selected:Set<string>,actual:any)=>{const index=built++;expect([actual.invocation,actual.control,actual.preparedCut]).toEqual([invocation,control,proof]);events.push("build:"+[...selected][0]);await Promise.resolve();if(index===options.fail)throw Error("failure");if(index===options.abort)controller.abort();return{outcome:{failed:index===options.failed?[{}]:[],staged:index===options.staged?[]:[{}]},completions:index===options.missing?[]:index===options.extra?[tokens[index],tokens[index]]:[tokens[index]]};}};
 const run=new Function(...Object.keys(bindings),code)(...Object.values(bindings));return{events,tokens,run:()=>run("/repo",invocation,control,proof,new Set(ids),ids[0])};
}

test("the candidate returns each issued completion in singleton order",async()=>{const h=harness(),result=await h.run();expect(result).toEqual(h.tokens);expect(Object.isFrozen(result)).toBe(true);expect(h.events).toEqual([...ids.map(id=>"plan:"+id),...ids.flatMap(id=>["proof","build:"+id,"proof"])]);});
test("invalid plan prevents every build",async()=>{for(let i=0;i<4;i++){const h=harness({invalidPlan:i});await expect(h.run()).rejects.toThrow();expect(h.events.some(event=>event.startsWith("build:"))).toBe(false);}});
test("failure, cancellation or incomplete completion stops later builds",async()=>{for(let i=0;i<4;i++)for(const type of ["fail","abort","failed","staged","missing","extra"] as const){const h=harness({[type]:i});await expect(h.run()).rejects.toThrow();expect(h.events.filter(event=>event.startsWith("build:")).length).toBe(i+1);}});
