import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {spawnSync} from "node:child_process";
import {fileURLToPath} from "node:url";
import {ownerAdmissionFrontierV1,closeBuildOwnerAdmissionV1,readBuildGraphSelectionV1,type BuildOwnerRegistryV1} from "../../🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

const registry=(names:readonly string[],catalogProviders:BuildOwnerRegistryV1["catalogProviders"]=[]):BuildOwnerRegistryV1=>({
 version:1,owners:names.map(name=>({name,root:name,manifest:name+"/📋️project.json",packages:[]})),catalogProviders,
});

interface Facts {
 targets:Record<string,string[]>;
 taskTargets?:Record<string,string[]>;
 dependencies?:string[];
 inputs?:Record<string,string[]>;
 generated?:Record<string,string[]>;
 files?:string[];
 observedFiles?:string[];
}

test("owner admission matches a sweep oracle through dependency, task and provider changes",async()=>{
 const python=process.platform==="win32"?"python":"python3",result=spawnSync(python,["-I",fileURLToPath(new URL("./🐍️.py",import.meta.url))],{input:JSON.stringify(fixture.cases),encoding:"utf8"});
 expect(result.status,result.stderr).toBe(0);
 const expected=JSON.parse(result.stdout);
 for(const row of fixture.cases){
  const rows:Record<string,Facts>=JSON.parse(JSON.stringify(row.rows)),calls:unknown[]=[],controller=new AbortController();
  let admission,error;
  try{
   admission=await closeBuildOwnerAdmissionV1(readBuildGraphSelectionV1(row.selection),registry(Object.keys(rows),row.providers),async(owner,targets,inputs)=>{
    controller.signal.throwIfAborted();
    calls.push([owner.name,targets,inputs]);
    const known=rows[owner.name]!,available=targets.length&&known.taskTargets!==undefined?known.taskTargets:known.targets;
    if(calls.length===row.abortAfter)controller.abort(Error("admission fixture cancelled"));
    return {project:{name:owner.name,targets:Object.fromEntries(Object.entries(available).map(([target,dependsOn])=>[target,{dependsOn}]))},files:known.files??[],
     dependencies:known.dependencies??[],...(known.generated===undefined?{}:{generatedDependencies:known.generated}),...(known.inputs===undefined?{}:{dependencyInputs:known.inputs}),
     ...(known.observedFiles===undefined?{}:{observedFiles:known.observedFiles})};
   });
  }catch(cause){error=(cause as Error).message;}
  expect({calls,admission,error},row.name).toEqual(expected[row.name]);
 }
});

test("the deep admission chain serializes only its newly dirty owners",async()=>{
 const names=Array.from({length:fixture.depth},(_,index)=>"n"+String(index).padStart(5,"0")),calls:string[]=[];
 const stringify=JSON.stringify;
 let revisions=0;
 JSON.stringify=((value:unknown,...arguments_:unknown[])=>{
  if(Array.isArray(value)&&value.length===2&&value.every(member=>Array.isArray(member)&&member.length===0))revisions++;
  return Reflect.apply(stringify,JSON,[value,...arguments_]);
 }) as typeof stringify;
 try{
  const actual=await closeBuildOwnerAdmissionV1({kind:"owners",projects:[names[0]!],exclude:[]},registry(names),async owner=>{
   calls.push(owner.name);
   const next=names[Number(owner.name.slice(1))+1];
   return {project:{name:owner.name,targets:{}},files:[],dependencies:next===undefined?[]:[next]};
  });
  expect(actual.owners).toEqual(names);
  expect(calls).toEqual(names);
  expect(revisions).toBe(names.length);
 }finally{JSON.stringify=stringify;}
});

test("speculative owner order matches the first eligible SQL rows without consuming them",()=>{
 const db=new Database(":memory:");
 try {
  db.exec("CREATE TABLE frontier(name TEXT PRIMARY KEY, pass INTEGER)");
  const frontier=ownerAdmissionFrontierV1(),insert=db.query("INSERT OR IGNORE INTO frontier VALUES (?,?)");
  for(let i=0;i<257;i++){
   const name="p"+((i*97)%257).toString().padStart(3,"0"),pass=i%3;
   frontier.add(name,pass);frontier.add(name,pass+1);insert.run(name,pass);
  }
  for(const pass of [0,1,2]){
   const names=db.query("SELECT name FROM frontier WHERE pass=? ORDER BY name").all(pass).map(row=>(row as {name:string}).name);
   for(let index=0;index<names.length;index++){
    for(const limit of [0,1,16,30])expect(frontier.peek(pass,limit)).toEqual(names.slice(index,index+limit));
    expect(frontier.take(pass)).toBe(names[index]);
   }
   expect(frontier.peek(pass,16)).toEqual([]);
  }
 } finally {db.close();}
});
