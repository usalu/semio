import {Database} from "bun:sqlite";
import {expect,test} from "bun:test";
import {nxChildLaunchesV1,nxLaunchWithoutParallelismV1,projectOwnedNxProcessEnvelopeV1} from "../🟦️.ts";
import {createScriptProcessEnvelope,withScriptProcessEnvelope} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import nxCallerSchema from "../../../../../⚡️caching/🚀️bootstrap/🔌️nx-plugin/📤️arguments/🧬️schema/📥️native-caller.json";
import {validateJsonSchemaSubset} from "../../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import fixture from "./🔣️.json";

const oracle=`with t as (select key,value,lag(value) over (order by key) prev from json_each(?1)),b as (select coalesce(min(key),1000000) k from json_each(?1) where value='--')
select json_group_array(value) value from (select value from t,b where key>=b.k or (value!='--parallel' and substr(value,1,11)!='--parallel=' and coalesce(prev,'')!='--parallel') order by key)`;

test("a launch without its parallelism grant equals the authored vector and an independent SQLite computation",()=>{
 const db=new Database(":memory:");
 try{for(const row of fixture.launchCases){const actual=nxLaunchWithoutParallelismV1(row.launch);expect(actual).toEqual(row.bare);expect(JSON.parse((db.query(oracle).get(JSON.stringify(row.launch)) as {value:string}).value)).toEqual(actual);}}finally{db.close();}
});

test("a selected Nx child is carried only when declared exactly or up to its parallelism grant",()=>{
 for(const row of fixture.childCases){
  const carried=nxChildLaunchesV1(fixture.declared,row.selection);
  if(row.carries==="declared")expect(carried).toEqual(fixture.declared);
  else if(row.carries==="declared-and-selection")expect(carried).toEqual([...fixture.declared,row.selection]);
  else expect(carried).toBeUndefined();
 }
});

test("the Nx child caller keeps the original checkout of its snapshot caller and stays closed",async()=>{
 const{snapshot,launch,rows}=fixture.originalRootCases;
 for(const row of rows){
  const run=launch.slice(1),capabilities={tool:"nx",workspaceRoot:snapshot,codeRoot:snapshot,...row.originalRoot===null?{}:{originalRoot:row.originalRoot},arguments:["repo",...run],selection:["repo",...run],buildMode:"prototype",native:{artifactDirectory:snapshot+"/target",transport:{maximumBytes:1024,maximumLines:16},child:{maximumElapsedMilliseconds:10000},network:{offline:false}},launches:[["repo",...run],launch]};
  const parent=createScriptProcessEnvelope({version:1,owner:"original-root-envelope",maximumElapsedMilliseconds:60000},capabilities as never,Date.now());
  await withScriptProcessEnvelope(parent,async invocation=>{
   const project=()=>projectOwnedNxProcessEnvelopeV1(row.root,invocation,run);
   if(!row.accepted){expect(project,row.id).toThrow();return;}
   const child=project().capabilities as {originalRoot?:string;workspaceRoot:string};
   expect(child.originalRoot??null,row.id).toBe(row.originalRoot);expect(child.workspaceRoot).toBe(snapshot);expect(validateJsonSchemaSubset(nxCallerSchema,child),row.id).toEqual([]);
  });
 }
});
