/** 🧮️ Read-only count over a sealed graph: the closures the native engine leaves to TypeScript because a process-wrapped owner stands in them, and how many cached targets declare each runtime input. Infers nothing, starts nothing, writes nothing.
 *
 * usage: bun --no-install count-steps-aside.ts <checkout> <generations directory | graph.json> [--json]
 *        bun --no-install count-steps-aside.ts --case count-steps-aside.case.json
 *
 * The generations directory is the one of the store that serves this checkout: `.cache/b/g/native/generations` for the private native store, else
 * `generations` below the shared cache store. A graph document with `graph.projects` or `graph.nodes`, as `compare-producers.py` reads, works too.
 */
import {readFileSync,statSync} from "node:fs";
import {join,resolve} from "node:path";
import {brotliDecompressSync} from "node:zlib";

type Row={[key:string]:any};
type Graph={projects:Map<string,Row>;dependencies:Map<string,Set<string>>};

const json=(path:string):Row=>JSON.parse(readFileSync(path,"utf8"));
const edgesInto=(graph:Graph,edges:unknown)=>{for(const edge of Array.isArray(edges)?edges:Object.values((edges??{}) as Row).flat() as Row[])if(edge?.source&&edge?.target){let known=graph.dependencies.get(edge.source);if(!known)graph.dependencies.set(edge.source,known=new Set());known.add(edge.target);}};
const project=(graph:Graph,name:string,row:Row)=>{graph.projects.set(name,{root:row.root,namedInputs:row.namedInputs??{},targets:row.targets??{}});for(const dependency of row.dependencies??[])edgesInto(graph,[typeof dependency==="string"?{source:name,target:dependency}:dependency]);};

function load(source:string):Graph{
 const graph:Graph={projects:new Map(),dependencies:new Map()};
 if(statSync(source).isDirectory()){
  const pointer=json(join(source,"current.json"));if(!pointer.manifest)throw Error("no sealed generation in "+source);
  const manifest=json(join(source,"m",pointer.manifest+".json")),fragment=(digest:string):Row=>JSON.parse(brotliDecompressSync(readFileSync(join(source,"o",digest+".json.br"))).toString("utf8"));
  for(const [name,row] of Object.entries(manifest.owners as Row)){const body=fragment(row.fragment);project(graph,name,body.node);edgesInto(graph,body.edges);}
  if(manifest.global)edgesInto(graph,fragment(manifest.global).edges);
 }else{
  const document=json(source),root=document.graph??document;
  for(const [name,row] of Object.entries((root.nodes??root.projects) as Row))project(graph,name,row.data??row);
  edgesInto(graph,root.dependencies);edgesInto(graph,root.edges);
 }
 return graph;
}

const executions=(target:Row):Row[]=>{const own=target.execution??target.options??{};return [own,...Object.values((target.configurations??{}) as Row).map(row=>({...own,...row.execution??row}))];};
const wrapped=(target:Row)=>executions(target).some(execution=>execution.ownerArguments&&!execution.nativeOwnerCommand);
const listed=(value:unknown):string[]=>value===undefined?[]:Array.isArray(value)?value as string[]:[value as string];

function count(graph:Graph,workspaceInputs:Row){
 const reach=new Map<string,Set<string>>();
 const upstream=(name:string,target:string,seen=new Set<string>()):string[]=>[...graph.dependencies.get(name)??[]].flatMap(next=>{
  if(seen.has(next)||!graph.projects.has(next))return [];seen.add(next);
  return graph.projects.get(next)!.targets[target]?[`${next}:${target}`]:upstream(next,target,seen);
 });
 const needs=(name:string,entry:any):string[]=>{
  if(typeof entry==="string"){
   if(entry.startsWith("^"))return upstream(name,entry.slice(1));
   if(graph.projects.get(name)!.targets[entry])return [`${name}:${entry}`];
   const at=entry.lastIndexOf(":");return at<0?[]:[`${entry.slice(0,at)}:${entry.slice(at+1)}`];
  }
  const targets=listed(entry?.target),projects=listed(entry?.projects);
  return targets.flatMap(target=>entry.dependencies||projects[0]==="dependencies"?upstream(name,target):(projects.length&&projects[0]!=="self"?projects:[name]).map(other=>`${other}:${target}`));
 };
 const split=(task:string):[string,string]=>{for(let at=task.indexOf(":");at>=0;at=task.indexOf(":",at+1))if(graph.projects.has(task.slice(0,at)))return [task.slice(0,at),task.slice(at+1)];return [task,""];};
 const behind=(task:string,open=new Set<string>()):Set<string>=>{
  const known=reach.get(task);if(known)return known;
  const [name,key]=split(task),target=graph.projects.get(name)?.targets[key],found=new Set<string>();
  if(!target||open.has(task))return found;open.add(task);
  if(wrapped(target))found.add(task);
  for(const entry of target.dependsOn??[])for(const next of needs(name,entry))for(const hit of behind(next,open))found.add(hit);
  open.delete(task);reach.set(task,found);return found;
 };

 const declared=new Map<string,Set<string>>();
 const lines=(name:string,entry:any,through:boolean,out:Map<string,boolean>,seen:Set<string>)=>{
  const row=graph.projects.get(name)!,group=(key:string)=>row.namedInputs[key]??workspaceInputs[key];
  const expand=(owner:string,key:string,upward:boolean)=>{
   const mark=`${owner} ${key} ${upward}`;if(seen.has(mark))return;seen.add(mark);
   for(const next of graph.projects.get(owner)!.namedInputs[key]??workspaceInputs[key]??[])lines(owner,next,upward,out,seen);
  };
  const above=(key:string)=>{const queue=[...graph.dependencies.get(name)??[]],visited=new Set<string>();while(queue.length){const next=queue.pop()!;if(visited.has(next)||!graph.projects.has(next))continue;visited.add(next);expand(next,key,true);queue.push(...graph.dependencies.get(next)??[]);}};
  if(typeof entry==="string"){if(entry.startsWith("^"))above(entry.slice(1));else if(group(entry))expand(name,entry,through);return;}
  if(entry?.runtime){out.set(entry.runtime,(out.get(entry.runtime)??true)&&through);return;}
  if(typeof entry?.input==="string"){if(entry.dependencies||listed(entry.projects)[0]==="dependencies")above(entry.input);else for(const other of listed(entry.projects).filter(other=>other!=="self").concat(entry.projects&&!listed(entry.projects).includes("self")?[]:[name]))if(graph.projects.has(other))expand(other,entry.input,through);}
 };

 const closures:Record<string,{targets:number;behindAProcessWrappedOwner:number}>={},blockers=new Map<string,number>(),crates=new Set<string>(),runtime=new Map<string,{own:number;onlyThroughDependencies:number}>();
 let targets=0,owners=0,cached=0;
 for(const [name,row] of graph.projects)for(const [key,target] of Object.entries(row.targets as Row)){
  targets++;if(wrapped(target))owners++;
  const found=behind(`${name}:${key}`),kind=closures[key]??={targets:0,behindAProcessWrappedOwner:0};kind.targets++;
  if(found.size){kind.behindAProcessWrappedOwner++;crates.add(name);for(const task of found)blockers.set(task,(blockers.get(task)??0)+1);}
  if(target.cache!==true)continue;cached++;
  const out=new Map<string,boolean>(),seen=new Set<string>();
  for(const entry of target.inputs??["default","^default"])lines(name,entry,false,out,seen);
  for(const [line,through] of out){const known=runtime.get(line)??{own:0,onlyThroughDependencies:0};known[through?"onlyThroughDependencies":"own"]++;runtime.set(line,known);declared.set(line,(declared.get(line)??new Set()).add(`${name}:${key}`));}
 }
 const sorted=<T>(map:Map<string,T>,weight:(value:T)=>number)=>[...map].sort((left,right)=>weight(right[1])-weight(left[1])||(left[0]<right[0]?-1:1));
 return {
  projects:graph.projects.size,targets,cachedTargets:cached,processWrappedTargets:owners,
  closuresBehindAProcessWrappedOwner:Object.values(closures).reduce((sum,row)=>sum+row.behindAProcessWrappedOwner,0),
  projectsWithSuchAClosure:crates.size,
  byTarget:Object.fromEntries(Object.entries(closures).filter(([,row])=>row.behindAProcessWrappedOwner).sort((left,right)=>right[1].behindAProcessWrappedOwner-left[1].behindAProcessWrappedOwner||(left[0]<right[0]?-1:1))),
  mostBlocking:sorted(blockers,value=>value).slice(0,20).map(([task,closed])=>({task,closures:closed})),
  runtimeInputs:sorted(runtime,row=>row.own+row.onlyThroughDependencies).map(([line,row])=>({line,...row})),
 };
}

const [first,second,...rest]=process.argv.slice(2);
if(first==="--case"){
 const corpus=json(second!),graph:Graph={projects:new Map(),dependencies:new Map()};
 for(const [name,row] of Object.entries(corpus.graph.projects as Row))project(graph,name,row);edgesInto(graph,corpus.graph.edges);
 const actual=JSON.stringify(count(graph,corpus.workspaceInputs)),expected=JSON.stringify(corpus.expected);
 if(actual!==expected){console.error("differs\n "+actual+"\n "+expected);process.exit(1);}
 console.log("case holds");
}else{
 if(!first||!second){console.error("usage: count-steps-aside.ts <checkout> <generations directory | graph.json> [--json]");process.exit(2);}
 const root=resolve(first),answers=json(join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json")).directRun?.runtimeAnswers??[],native=new Set(answers.map((row:Row)=>row.line));
 const found=count(load(resolve(second)),json(join(root,"nx.json")).namedInputs??{}),report={...found,runtimeInputs:found.runtimeInputs.map(row=>({...row,answeredWithoutAProcess:native.has(row.line)}))};
 if(rest.includes("--json"))console.log(JSON.stringify(report,null,1));
 else{
  const {byTarget,mostBlocking,runtimeInputs,...totals}=report;console.log(totals);console.table(byTarget);console.table(mostBlocking);console.table(runtimeInputs);
 }
}
