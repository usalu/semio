import{readFileSync,writeFileSync}from"node:fs";
import{spawnSync}from"node:child_process";
const G="/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph";
const {KIND_RULES_V1,verifyObservedV1}=await import(G+"/🧮️derived-nodes/🧩️kinds/🟨️.mjs") as any;
const {createDerivedGraphV1}=await import(G+"/🧮️derived-nodes/🟨️.mjs") as any;
const casesPath=process.argv[2]!,python=process.argv[3]??"python3",oracle=G+"/🧮️derived-nodes/🧪️tests/🐍️oracle/🐍️.py";
const document=JSON.parse(readFileSync(casesPath,"utf8"));
const normalize=(value:unknown)=>JSON.parse(JSON.stringify(value));
for(const item of document.cases){
 const files=new Map<string,string>(Object.entries(item.files));
 const world={read:async(path:string)=>{const text=files.get(path);return text===undefined?undefined:Buffer.from(text);},files:async()=>[...files.keys()]};
 const environment={listProjectFiles:async()=>[...files.keys()].filter(path=>/(^|\/)(📋️project\.json|Cargo\.toml)$/u.test(path)).sort(),readdir:async()=>[]};
 const graph=createDerivedGraphV1({rules:KIND_RULES_V1,world,environment,verifyObserved:verifyObservedV1});
 const set=normalize((await graph.get(graph.key("project-set","workspace",{}))).value);
 const nodes:Record<string,unknown>={};
 const scenario:any={id:item.id,files:item.files,projects:{},requests:["project-set|workspace"],steps:[]};
 for(const project of set.projects){
  if(project.unavailable)continue;
  const base=project.root===""?"":project.root+"/",manifests=project.files.map((name:string)=>base+name);
  scenario.projects[project.root]={manifests};scenario.requests.push("project|"+project.root);
  nodes[project.root]=normalize((await graph.get(graph.key("project",project.root,{root:project.root,manifests}))).value);
 }
 const run=spawnSync(python,["-I",oracle,"run"],{input:JSON.stringify(scenario),encoding:"utf8"});
 if(run.status!==0)throw Error("python oracle failed: "+run.stderr);
 const values=JSON.parse(run.stdout).steps[0].values;
 const same=JSON.stringify(values["project-set|workspace"])===JSON.stringify(set)||JSON.stringify(sortKeys(values["project-set|workspace"]))===JSON.stringify(sortKeys(set));
 if(!same)throw Error("python and bun project-set differ for "+item.id+"\n"+JSON.stringify(values["project-set|workspace"])+"\n"+JSON.stringify(set));
 for(const root of Object.keys(nodes))if(JSON.stringify(sortKeys(values["project|"+root]))!==JSON.stringify(sortKeys(nodes[root])))throw Error("python and bun project differ for "+item.id+" "+root+"\n"+JSON.stringify(values["project|"+root])+"\n"+JSON.stringify(nodes[root]));
 item.expected={set,nodes};
 console.log("oracle agrees:",item.id,set.projects.length,"projects");
}
function sortKeys(value:any):any{return Array.isArray(value)?value.map(sortKeys):value&&typeof value==="object"?Object.fromEntries(Object.keys(value).sort().map(key=>[key,sortKeys(value[key])])):value;}
writeFileSync(casesPath,JSON.stringify(document,null,1)+"\n");
