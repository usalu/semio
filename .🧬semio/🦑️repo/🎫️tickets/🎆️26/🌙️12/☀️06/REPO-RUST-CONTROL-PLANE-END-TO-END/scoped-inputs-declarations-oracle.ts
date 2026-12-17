import {deepStrictEqual} from "node:assert";
import {join} from "node:path";
import {Database} from "bun:sqlite";

const root=join(process.cwd(),"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build");
const {buildTaskInputsV1,planBuildTasksV1}=await import(join(root,"🧮️task-model/🟦️.ts"));
const fixture=await Bun.file(join(root,"🕸️graph/🔍️projection/🧪️tests/scoped-task-inputs.json")).json();
const defaultFiles=["{projectRoot}/**/*"],id="app:build:release";
const db=new Database(":memory:");
try {
 const leaf=db.query<{row:string},[string]>(`WITH input AS (
  SELECT ?1 AS raw, coalesce(json_extract(?1,'$.fileset'),json_extract(?1,'$')) AS file
 ) SELECT CASE
  WHEN json_type(raw,'$.env')='text' THEN json_object('kind','environment','name',json_extract(raw,'$.env'))
  WHEN json_type(raw,'$.runtime')='text' THEN json_object('kind','runtime','command',json_extract(raw,'$.runtime'))
  WHEN json_type(raw,'$.dependentTasksOutputFiles')='text' THEN json_object('kind','dependency-outputs')
  WHEN json_type(raw,'$.externalDependencies')='array' THEN json_object('kind','external','names',
   json((SELECT json_group_array(value) FROM (SELECT value FROM json_each(raw,'$.externalDependencies') ORDER BY value))))
  ELSE json_object('kind','file','exclude',json(CASE WHEN substr(file,1,1)='!' THEN 'true' ELSE 'false' END),
   'pattern',replace(replace(ltrim(file,'!'),'{projectRoot}/','app/'),'{workspaceRoot}/','')) END AS row FROM input`);
 let compared=0;
 for(const row of fixture.rows.filter((row:{expected?:unknown})=>Array.isArray(row.expected))){
  const task={execution:{kind:"noop"},configurations:{release:{execution:{}}},...row.inputs===undefined?{}:{inputs:row.inputs}};
  const graph={version:1,projects:{app:{name:"app",root:"app",namedInputs:row.ownerGroups??{},targets:{build:task}}},
   dependencies:[],namedInputs:row.globalGroups??{}};
  const plan=planBuildTasksV1(graph,{tasks:[id],excludeDependencies:true});
  const actual=buildTaskInputsV1(graph,plan.tasks[id]);
  const group=(name:string)=>graph.projects.app.namedInputs[name]??graph.namedInputs[name]??(name==="default"?defaultFiles:undefined);
  const expand=(items:readonly (string|{input?:string})[],depth:number):unknown[]=>{
   if(depth>32)throw Error("Fixture named input cycle");
   return items.flatMap(item=>{
    const name=typeof item==="string"?item:item.input;
    const named=name&&group(name);
    return named?expand(named,depth+1):[JSON.parse(leaf.get(JSON.stringify(item))!.row)];
   });
  };
  deepStrictEqual(actual,row.expected,row.name);
  deepStrictEqual(expand(row.inputs??defaultFiles,0),actual,row.name);
  compared++;
 }
 console.log(`TypeScript and SQLite agree on ${compared} scoped declaration results`);
} finally {
 db.close();
}
