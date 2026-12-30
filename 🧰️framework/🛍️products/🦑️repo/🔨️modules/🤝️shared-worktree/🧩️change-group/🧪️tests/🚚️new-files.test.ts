/** 🚚️ A set with new files leaves in two steps: the new files first, the old ones when a journal names every new file they need with its present bytes. Shared vectors, played again by Python, with injected clocks, journals, index and courier verdicts.
 * @see ../🛡️guard/🟦️.ts */
import {afterAll,expect,test} from "bun:test";
import Ajv from "ajv";
import {createHash} from "node:crypto";
import {mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {typescriptFactsV1} from "../../🧩️missing-half/🔌️adapters/🟦️.ts";
import {conflictedV1} from "../../🔁️replica/📣️conflicts/🔒️holds/🟦️.ts";
import {groupEventsV1,openGroupsV1} from "../🟦️.ts";
import {guardStateV1,guardTurnV1,type GuardTurnOptionsV1} from "../🛡️guard/🟦️.ts";
import schema from "../🧬️schema/🔣️.json";
import fixture from "./🧫️fixtures/🚚️new-files.json";

const scratch:string[]=[];
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const write=(root:string,path:string,text:string):void=>{mkdirSync(dirname(join(root,path)),{recursive:true});writeFileSync(join(root,path),text);};

test("the new-file vectors match the schema and the Python reading of them",()=>{
 expect(new Ajv({strict:false}).compile({$ref:"#/definitions/NewFilesFixture",definitions:schema.definitions})(fixture)).toBe(true);
 const ran=Bun.spawnSync(["python3","-I",join(import.meta.dir,"🚚️new-files.py")]);
 expect([ran.exitCode,ran.stderr.toString()]).toEqual([0,""]);
});

for(const row of fixture.cases)test(row.name,()=>{
 const root=mkdtempSync(join(tmpdir(),"group-new-"));scratch.push(root);
 const state=guardStateV1(),journal=new Map<string,Set<string>>(),refused=new Map<string,string>(),tracked=new Set(row.tracked);
 const sha=(path:string):string=>createHash("sha256").update(readFileSync(join(root,path))).digest("hex");
 const record=(paths:readonly string[]):void=>{for(const path of paths)(journal.get(path)??journal.set(path,new Set()).get(path)!).add(sha(path));};
 const options:GuardTurnOptionsV1={holds:true,named:(path,bytes)=>{const known=journal.get(path);return known===undefined?"never":known.has(bytes)?"bytes":"other";},tracked:paths=>new Set(paths.filter(path=>tracked.has(path))),refused:path=>refused.get(path)};
 for(const[path,text]of Object.entries(row.before as unknown as Record<string,string>))write(root,path,text);
 let now=1000;
 for(const step of row.steps){
  const early=(step as {journalBeforeWrite?:boolean}).journalBeforeWrite===true,changes=Object.entries(step.write as Record<string,string>);
  if(early)record(step.journal);
  for(const[path,text]of changes)write(root,path,text);
  if(!early)record(step.journal);
  for(const[path,verdict]of Object.entries(step.refused as Record<string,string>))refused.set(path,verdict);
  guardTurnV1(root,state,changes.map(([path])=>path),typescriptFactsV1,{...options,now:()=>now});
  for(const later of[4000,14_000,28_000])guardTurnV1(root,state,[],typescriptFactsV1,{...options,now:()=>now+later});
  now+=1_000_000;
  const groups=openGroupsV1(groupEventsV1(root));
  const held=groups.flatMap(group=>group.members.map(member=>member.path)).filter(path=>conflictedV1(root,path)).sort();
  const waits=[...new Set(groups.flatMap(group=>group.missing).map(problem=>{const extra=problem.reason.split(" <- ")[0]!.split(" ").slice(1).join(" ");return problem.reason.startsWith("new-file-not-sent")&&extra!==""?`${problem.path} (${extra})`:problem.path;}))].sort();
  expect({held,waits}).toEqual(step.expected);
 }
});
