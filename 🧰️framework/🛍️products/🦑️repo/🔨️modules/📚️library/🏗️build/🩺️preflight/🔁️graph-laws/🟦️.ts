import {lstatSync,readFileSync} from "node:fs";
import {join,posix} from "node:path";
import {runToolSyncV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧰️tools/🟦️.ts";
import {gitV1} from "../../../../../../../🔨️modules/🏃️process/🧰️tools/🌿️git/🟦️.ts";
import texts from "./📖️texts/🔣️.json" with {type:"json"};

/** 🧾️ One declared target as the laws read it: its prerequisites, inputs, outputs and command. */
export type GraphLawTargetV1=Readonly<{dependsOn?:readonly unknown[];inputs?:readonly unknown[];outputs?:readonly string[];command?:string}>;
/** 📋️ One project manifest. */
export type GraphLawProjectV1=Readonly<{name:string;root:string;manifest:string;implicitDependencies?:readonly string[];namedInputs?:Readonly<Record<string,readonly unknown[]>>;targets:Readonly<Record<string,GraphLawTargetV1>>}>;
/** 🍳️ One Cargo preparation recipe: the script and the command a crate runs before its targets. */
export type GraphLawRecipeV1=Readonly<{manifest:string;directory:string;script:string;command:readonly string[]}>;
/** 🌍️ Everything the laws read: the declared tables only, never a graph read. */
export type GraphLawWorldV1=Readonly<{projects:readonly GraphLawProjectV1[];namedInputs:Readonly<Record<string,readonly unknown[]>>;dependencies:readonly Readonly<{from:string;to:string;file:string;key:string}>[];files:readonly string[];ignored:readonly string[];recipes:readonly GraphLawRecipeV1[];scripts:Readonly<Record<string,readonly string[]>>}>;
/** 📍️ The file and key that create an edge or a finding. */
export type GraphLawDeclarationV1=Readonly<{file:string;key:string}>;
/** 🔗️ One edge of the task relation: `from` needs `to`. */
export type GraphLawEdgeV1=Readonly<{from:string;to:string;kind:"dependsOn"|"output-feeds-input"|"preparation";declarations:readonly GraphLawDeclarationV1[];via?:string}>;
/** ♻️ The shortest cycle of one strongly connected set of tasks. */
export type GraphLawCycleV1=Readonly<{component:readonly string[];edges:readonly GraphLawEdgeV1[]}>;
/** 🚨️ One finding of a law. */
export type GraphLawFindingV1=Readonly<{law:"cycle"|"outputs"|"preparation"|"manifest";code:string;severity:"error"|"warning";subject:string;other?:string;path?:string;declarations:readonly GraphLawDeclarationV1[];cycle?:GraphLawCycleV1}>;
/** ▶️ One preparation step handed to the executor. */
export type GraphLawStepV1=Readonly<{id:string;directory:string;script:string;command:readonly string[];project:string;target:string;declared:readonly string[]}>;
/** 🎭️ Runs one step and answers the workspace-relative paths it published. */
export type GraphLawExecutorV1=(step:GraphLawStepV1,signal:AbortSignal)=>Promise<readonly string[]>;
type ReadCycles=(edges:readonly GraphLawEdgeV1[])=>Promise<readonly GraphLawCycleV1[]>;
type ReadPreparation=(world:GraphLawWorldV1,executor:GraphLawExecutorV1|undefined,signal:AbortSignal)=>Promise<readonly GraphLawFindingV1[]>;
type ReadOutputs=(world:GraphLawWorldV1,signal:AbortSignal)=>Promise<readonly GraphLawFindingV1[]>;
/** 📈️ The verdict of all laws. */
export type GraphLawReportV1=Readonly<{findings:readonly GraphLawFindingV1[];blocking:readonly GraphLawFindingV1[];errors:number;warnings:number;tasks:number;edges:number;millis:number}>;
/** 🔌️ The seams of the reader: tracked files, file contents, git's ignore answer and the changed paths. */
export type GraphLawPortV1=Readonly<{list():readonly string[];read(path:string):string|undefined;ignored(probes:readonly string[]):readonly string[];changed():readonly string[]|undefined}>;
export type GraphLawLanguageV1="en"|"de";
/** 🚧️ Signals that the declared tables cannot be listed here (no git work tree), so the laws were not run. */
export class GraphLawUnavailableV1 extends Error{constructor(){super("Build graph laws need a git work tree to list the declared tables");}}
/** 🌐️ The notice printed in both languages, or in one, when the laws could not run. */
export const graphLawUnavailableLinesV1=(language?:GraphLawLanguageV1):string[]=>(language?[language]:(["en","de"] as const)).map(lang=>texts.labels.unavailable[lang]);
type Shape=readonly string[];
type Task=Readonly<{id:string;project:GraphLawProjectV1;name:string;target:GraphLawTargetV1}>;

const wild=/[*?]/u,fileLike=/^[^.].*\.[A-Za-z0-9]{1,8}$/u;
/** 🧱️ Expands every `{a,b}` of a glob into its alternatives. */
export function braceExpandV1(text:string):string[]{const open=/\{([^{}]*,[^{}]*)\}/u.exec(text);return open?open[1]!.split(",").flatMap(part=>braceExpandV1(text.slice(0,open.index)+part+text.slice(open.index+open[0].length))):[text];}
/** 🧭️ Resolves the root tokens and dot segments of a declared path into workspace-relative segments. */
export function graphLawSegmentsV1(text:string,root?:string):string[]{
 const path=root===undefined?text:text.replace(/\{projectRoot\}|\{workspaceRoot\}/gu,token=>token==="{projectRoot}"?root:"");
 const out:string[]=[];for(const part of path.split("/")){if(part===""||part===".")continue;if(part==="..")out.pop();else out.push(part);}return out;
}
const segmentMemo=new Map<string,boolean>();
function segmentsIntersect(a:string,b:string):boolean{
 const key=a+"\0"+b,known=segmentMemo.get(key);if(known!==undefined)return known;
 const memo=new Map<number,boolean>(),width=b.length+1,go=(i:number,j:number):boolean=>{
  const at=i*width+j,hit=memo.get(at);if(hit!==undefined)return hit;let result=false;const x=a[i],y=b[j];
  if(i===a.length&&j===b.length)result=true;
  else if(x==="*"&&(go(i+1,j)||(j<b.length&&go(i,j+1))))result=true;
  else if(y==="*"&&(go(i,j+1)||(i<a.length&&go(i+1,j))))result=true;
  else if(i<a.length&&j<b.length&&x!=="*"&&y!=="*"&&(x===y||x==="?"||y==="?")&&go(i+1,j+1))result=true;
  memo.set(at,result);return result;
 },result=go(0,0);segmentMemo.set(key,result);return result;
}
/** ✂️ Holds when some path matches both globs: `**` is any run of segments, `*` any run of characters inside one, `?` one character. */
export function globsIntersectV1(a:Shape,b:Shape):boolean{
 const memo=new Map<number,boolean>(),width=b.length+1,go=(i:number,j:number):boolean=>{
  const at=i*width+j,hit=memo.get(at);if(hit!==undefined)return hit;let result=false;const x=a[i],y=b[j];
  if(i===a.length&&j===b.length)result=true;
  else if(x==="**"&&(go(i+1,j)||(j<b.length&&go(i,j+1))))result=true;
  else if(y==="**"&&(go(i,j+1)||(i<a.length&&go(i+1,j))))result=true;
  else if(i<a.length&&j<b.length&&x!=="**"&&y!=="**"&&segmentsIntersect(x!,y!)&&go(i+1,j+1))result=true;
  memo.set(at,result);return result;
 };
 return go(0,0);
}
const literalOf=(shape:Shape):string[]=>{const out:string[]=[];for(const part of shape){if(part==="**"||wild.test(part))break;out.push(part);}return out;};
const probeOf=(shape:Shape):string=>[...literalOf(shape),"x"].join("/");
const sampleOf=(shape:Shape):string[]=>shape.map(part=>part==="**"?"x":part.replace(/[*?]/gu,"x"));
function shapesOf(raw:string,root:string,files:ReadonlySet<string>):Shape[]{
 const out:Shape[]=[];
 for(const text of braceExpandV1(raw)){const shape=graphLawSegmentsV1(text,root),last=shape.at(-1);out.push(shape);if(last===undefined)out.push(["**"]);else if(last!=="**"&&!wild.test(last)&&!files.has(shape.join("/"))&&!fileLike.test(last))out.push([...shape,"**"]);}
 return out;
}
const taskId=(project:string,target:string):string=>`${project}:${target}`;
const named=(pattern:string,text:string):boolean=>new RegExp("^"+pattern.replace(/[.+^${}()|[\]\\]/gu,"\\$&").replace(/\*/gu,".*")+"$","u").test(text);
function inputsOf(project:GraphLawProjectV1,target:GraphLawTargetV1,world:GraphLawWorldV1,files:ReadonlySet<string>):Readonly<{positive:Shape[];negative:Shape[]}>{
 const positive:Shape[]=[],negative:Shape[]=[];
 const walk=(entry:unknown,negated:boolean,seen:readonly string[]):void=>{
  if(typeof entry!=="string"||entry.startsWith("^"))return;
  if(entry.startsWith("!")){walk(entry.slice(1),true,seen);return;}
  if(entry.includes("/")||entry.includes("{")){(negated?negative:positive).push(...shapesOf(entry,project.root,files));return;}
  const body=project.namedInputs?.[entry]??world.namedInputs[entry];if(!body||seen.includes(entry))return;for(const item of body)walk(item,negated,[...seen,entry]);
 };
 for(const entry of target.inputs??[])walk(entry,false,[]);return{positive,negative};
}
type Trie={children:Map<string,Trie>;items:{id:string;shape:Shape;negative:readonly Shape[]}[]};
const emptyTrie=():Trie=>({children:new Map(),items:[]});
function candidates(root:Trie,shape:Shape):Trie["items"]{
 const out:Trie["items"]=[...root.items];let node=root;
 for(const part of literalOf(shape)){const next=node.children.get(part);if(!next)return out;node=next;out.push(...node.items);}
 const stack=[...node.children.values()];while(stack.length){const child=stack.pop()!;out.push(...child.items);stack.push(...child.children.values());}return out;
}
function taskTable(world:GraphLawWorldV1):Map<string,Task>{
 const tasks=new Map<string,Task>();for(const project of world.projects)for(const [name,target] of Object.entries(project.targets))tasks.set(taskId(project.name,name),{id:taskId(project.name,name),project,name,target});return tasks;
}
const compare=(a:string,b:string):number=>a<b?-1:a>b?1:0;
/** 🕸️ The task relation from the declared tables: dependsOn entries, outputs that another target's inputs match, and preparation steps. */
export function graphLawEdgesV1(world:GraphLawWorldV1,signal?:AbortSignal):GraphLawEdgeV1[]{
 const tasks=taskTable(world),files=new Set(world.files),ignored=new Set(world.ignored),edges=new Map<string,GraphLawEdgeV1>(),byRoot=new Map<string,GraphLawProjectV1[]>(),byName=new Map(world.projects.map(project=>[project.name,project]));
 for(const project of world.projects)byRoot.set(project.root,[...byRoot.get(project.root)??[],project]);
 const neighbours=new Map<string,string[]>(),link=(from:string,to:string):void=>{neighbours.set(from,[...neighbours.get(from)??[],to]);};
 for(const row of world.dependencies)link(row.from,row.to);
 for(const project of world.projects)for(const name of project.implicitDependencies??[]){const other=byName.get(name);if(other)link(project.root,other.root);}
 const add=(edge:GraphLawEdgeV1):void=>{if(edge.from===edge.to)return;const key=`${edge.from}\0${edge.to}\0${edge.kind}`;if(!edges.has(key))edges.set(key,edge);};
 const upstream=(origin:GraphLawProjectV1,pattern:string):Task[]=>{
  const found:Task[]=[],seen=new Set<string>([origin.root]),pending=[...neighbours.get(origin.root)??[]];
  while(pending.length){const directory=pending.shift()!;if(seen.has(directory))continue;seen.add(directory);let hit=false;
   for(const project of byRoot.get(directory)??[])for(const name of Object.keys(project.targets))if(named(pattern,name)){found.push(tasks.get(taskId(project.name,name))!);hit=true;}
   if(!hit)pending.push(...neighbours.get(directory)??[]);}
  return found;
 };
 for(const task of tasks.values()){
  signal?.throwIfAborted();const declaration=[{file:task.project.manifest,key:`targets.${task.name}.dependsOn`}];
  for(const entry of task.target.dependsOn??[]){
   const row:{target?:unknown;projects?:string|readonly string[];dependencies?:boolean}=typeof entry==="string"?{target:entry}:entry as {target?:unknown;projects?:string|readonly string[];dependencies?:boolean};if(typeof row.target!=="string")continue;
   let pattern=row.target,project=task.project.name,upward=row.dependencies===true||row.projects==="dependencies";
   if(pattern.startsWith("^")){pattern=pattern.slice(1);upward=true;}
   else if(typeof entry==="string"){const split=pattern.indexOf(":");if(split>=0&&byName.has(pattern.slice(0,split))){project=pattern.slice(0,split);pattern=pattern.slice(split+1);}}
   const targets:Task[]=[];
   if(upward)targets.push(...upstream(task.project,pattern));
   else{const owners=typeof row.projects==="string"&&row.projects!=="self"?[row.projects]:Array.isArray(row.projects)?row.projects as string[]:[project];for(const owner of owners){const found=byName.get(owner);if(found)for(const name of Object.keys(found.targets))if(named(pattern,name))targets.push(tasks.get(taskId(found.name,name))!);}}
   for(const other of targets)add({from:task.id,to:other.id,kind:"dependsOn",declarations:declaration});
  }
 }
 const trie=emptyTrie(),outputs=new Map<string,Shape[]>();
 for(const task of tasks.values()){
  const shapes=(task.target.outputs??[]).filter(text=>!text.startsWith("!")).flatMap(text=>shapesOf(text,task.project.root,files)).filter(shape=>!ignored.has(probeOf(shape)));if(shapes.length)outputs.set(task.id,shapes);
  const {positive,negative}=inputsOf(task.project,task.target,world,files);
  for(const shape of positive){let node=trie;for(const part of literalOf(shape)){let next=node.children.get(part);if(!next){next=emptyTrie();node.children.set(part,next);}node=next;}node.items.push({id:task.id,shape,negative});}
 }
 for(const [producer,shapes] of outputs){
  signal?.throwIfAborted();const owner=tasks.get(producer)!;
  for(const shape of shapes){const sample=sampleOf(shape);
   for(const item of candidates(trie,shape)){
    if(item.id===producer||!globsIntersectV1(shape,item.shape)||item.negative.some(negative=>globsIntersectV1(negative,sample)))continue;
    const consumer=tasks.get(item.id)!;add({from:item.id,to:producer,kind:"output-feeds-input",declarations:[{file:consumer.project.manifest,key:`targets.${consumer.name}.inputs`},{file:owner.project.manifest,key:`targets.${owner.name}.outputs`}],via:`${shape.join("/")} ~ ${item.shape.join("/")}`});
   }
  }
 }
 for(const recipe of world.recipes){
  const id=`${recipe.directory}#${recipe.command.join(" ")}`,declarations=[{file:recipe.manifest,key:"package.metadata.semio.preparation"}],script=graphLawSegmentsV1(`${recipe.directory}/${recipe.script}`).join("/"),command=`repo ./📜️script.ts ${recipe.command.join(" ")}`;
  for(const project of byRoot.get(recipe.directory)??[])for(const [name,target] of Object.entries(project.targets))if((target.inputs??[]).includes("cargoToolchain"))add({from:taskId(project.name,name),to:id,kind:"preparation",declarations:[{file:project.manifest,key:`targets.${name}.inputs`},...declarations]});
  const scriptRoot=script.split("/").slice(0,-1).join("/");
  for(const project of byRoot.get(scriptRoot)??[])for(const [name,target] of Object.entries(project.targets))if(target.command===command)add({from:id,to:taskId(project.name,name),kind:"preparation",declarations});
 }
 return [...edges.values()].sort((a,b)=>compare(a.from,b.from)||compare(a.to,b.to)||compare(a.kind,b.kind));
}
/** 🔁️ Finds every set of tasks that need each other and returns, per set, its shortest cycle with the declaration of each edge. */
export function graphLawCyclesV1(edges:readonly GraphLawEdgeV1[]):GraphLawCycleV1[]{
 const out=new Map<string,GraphLawEdgeV1[]>();for(const edge of edges)out.set(edge.from,[...out.get(edge.from)??[],edge]);
 const nodes=[...new Set(edges.flatMap(edge=>[edge.from,edge.to]))].sort(compare),index=new Map<string,number>(),low=new Map<string,number>(),onStack=new Set<string>(),stack:string[]=[],components:string[][]=[];let counter=0;
 for(const start of nodes){
  if(index.has(start))continue;const work:{node:string;next:number}[]=[{node:start,next:0}];index.set(start,counter);low.set(start,counter++);stack.push(start);onStack.add(start);
  while(work.length){
   const frame=work.at(-1)!,list=out.get(frame.node)??[];
   if(frame.next<list.length){const to=list[frame.next++]!.to;
    if(!index.has(to)){index.set(to,counter);low.set(to,counter++);stack.push(to);onStack.add(to);work.push({node:to,next:0});}
    else if(onStack.has(to))low.set(frame.node,Math.min(low.get(frame.node)!,index.get(to)!));
   }else{
    work.pop();const parent=work.at(-1);if(parent)low.set(parent.node,Math.min(low.get(parent.node)!,low.get(frame.node)!));
    if(low.get(frame.node)===index.get(frame.node)){const component:string[]=[];for(;;){const member=stack.pop()!;onStack.delete(member);component.push(member);if(member===frame.node)break;}
     if(component.length>1||(out.get(frame.node)??[]).some(edge=>edge.to===frame.node))components.push(component.sort(compare));}
   }
  }
 }
 return components.sort((a,b)=>compare(a[0]!,b[0]!)).map(component=>{
  const members=new Set(component);let best:GraphLawEdgeV1[]|undefined;
  for(const start of component){
   const parent=new Map<string,GraphLawEdgeV1>(),queue=[start],seen=new Set([start]);let found:GraphLawEdgeV1[]|undefined;
   for(let at=0;at<queue.length&&!found;at++){const node=queue[at]!;
    for(const edge of (out.get(node)??[]).filter(row=>members.has(row.to)).sort((a,b)=>compare(a.to,b.to))){
     if(edge.to===start){const path=[edge];for(let cursor=node;cursor!==start;cursor=parent.get(cursor)!.from)path.unshift(parent.get(cursor)!);found=path;break;}
     if(!seen.has(edge.to)){seen.add(edge.to);parent.set(edge.to,edge);queue.push(edge.to);}
    }}
   if(found&&(!best||found.length<best.length))best=found;
  }
  return{component,edges:best!};
 });
}
const cycleFinding=(cycle:GraphLawCycleV1):GraphLawFindingV1=>({law:"cycle",code:"cycle",severity:"error",subject:[...cycle.edges.map(edge=>edge.from),cycle.edges[0]!.from].join(" -> "),declarations:cycle.edges.flatMap(edge=>edge.declarations),cycle});
/** 🌀️ The cycle law. */
export function taskCycleLawV1(world:GraphLawWorldV1,signal?:AbortSignal):GraphLawFindingV1[]{return graphLawCyclesV1(graphLawEdgesV1(world,signal)).map(cycleFinding);}
/** 🎚️ Collects the normalized declaration shapes and ignore observations used by output decisions. */
export function graphLawOutputObservationsV1(world:GraphLawWorldV1,signal:AbortSignal){
 const files=new Set(world.files),ignored=new Set(world.ignored),prefixes=new Set<string>();
 const text:string[]=[],shapes:number[][]=[],words=new Map<string,number>(),patterns=new Map<string,number>();
 const word=(value:string):number=>{
  const known=words.get(value);
  if(known!==undefined)return known;
  const at=text.length;text.push(value);words.set(value,at);return at;
 };
 const pattern=(path:Shape):number=>{
  const parts=path.map(word),key=parts.join(","),known=patterns.get(key);
  if(known!==undefined)return known;
  const at=shapes.length;shapes.push(parts);patterns.set(key,at);return at;
 };
 const tasks=[...taskTable(world).values()].flatMap(({id,project,name,target})=>{
  signal.throwIfAborted();
  const outputs=(target.outputs??[]).filter(text=>!text.startsWith("!")).flatMap(text=>shapesOf(text,project.root,files)).map(shape=>{
   const hidden=ignored.has(probeOf(shape)),literal=literalOf(shape);
   if(!hidden&&literal.length!==shape.length)prefixes.add(literal.join("/"));
   return {shape:pattern(shape),hidden};
  });
  const {positive,negative}=inputsOf(project,target,world,files);
  if(!outputs.length&&!positive.length)return [];
  return [{id:word(id),name:word(name),manifest:word(project.manifest),positive:[...new Set(positive.map(pattern))],negative:outputs.length?[...new Set(negative.map(pattern))]:[],outputs}];
 });
 function* sources():Iterable<string>{
  if(!prefixes.size)return;
  for(const path of world.files){
   signal.throwIfAborted();
   if(prefixes.has("")){yield path;continue;}
   for(let at=path.lastIndexOf("/");at>=0;at=path.lastIndexOf("/",at-1)){
    if(prefixes.has(path.slice(0,at))){yield path;break;}
    if(at===0)break;
   }
  }
 }
 return {table:{text,shapes,tasks},sources:sources()};
}
/** 📏️ The narrow outputs law: outputs may not overlap other outputs, wrap other targets' inputs wholesale or be a parent of tracked source files; a target that reads its own output is warned. */
export function narrowOutputsLawV1(world:GraphLawWorldV1,signal?:AbortSignal):GraphLawFindingV1[]{
 const tasks=taskTable(world),files=new Set(world.files),sorted=[...world.files].sort(compare),ignored=new Set(world.ignored),findings:GraphLawFindingV1[]=[],trie=emptyTrie(),own=new Map<string,Readonly<{shape:Shape;hidden:boolean}>[]>(),inputs=new Map<string,Readonly<{positive:Shape[];negative:Shape[]}>>();
 const declared=(task:Task,key:string)=>[{file:task.project.manifest,key:`targets.${task.name}.${key}`}];
 for(const task of tasks.values()){
  const shapes=(task.target.outputs??[]).filter(text=>!text.startsWith("!")).flatMap(text=>shapesOf(text,task.project.root,files)).map(shape=>({shape,hidden:ignored.has(probeOf(shape))}));own.set(task.id,shapes);inputs.set(task.id,inputsOf(task.project,task.target,world,files));
  for(const shape of inputs.get(task.id)!.positive){let node=trie;for(const part of literalOf(shape)){let next=node.children.get(part);if(!next){next=emptyTrie();node.children.set(part,next);}node=next;}node.items.push({id:task.id,shape,negative:[]});}
 }
 const outputTrie=emptyTrie(),pairs=new Set<string>();
 for(const [id,shapes] of own)for(const {shape} of shapes){let node=outputTrie;for(const part of literalOf(shape)){let next=node.children.get(part);if(!next){next=emptyTrie();node.children.set(part,next);}node=next;}node.items.push({id,shape,negative:[]});}
 for(const [id,shapes] of [...own].sort((a,b)=>compare(a[0],b[0]))){
  signal?.throwIfAborted();const task=tasks.get(id)!,reported=new Set<string>();
  for(const {shape,hidden} of shapes){
   const path=shape.join("/");
   for(const item of candidates(outputTrie,shape)){if(item.id<=id||pairs.has(id+"\0"+item.id)||!globsIntersectV1(shape,item.shape))continue;pairs.add(id+"\0"+item.id);findings.push({law:"outputs",code:"output-overlaps-output",severity:"error",subject:id,other:item.id,path,declarations:[...declared(task,"outputs"),...declared(tasks.get(item.id)!,"outputs")]});}
   if(hidden)continue;
   const sample=sampleOf(shape);
   for(const item of candidates(trie,shape)){
    if(item.id===id)continue;const inner=shape.slice(0,-1),prefix_=literalOf(item.shape),wraps=shape.at(-1)==="**"&&!inner.some(part=>wild.test(part))&&prefix_.length>=inner.length&&prefix_.slice(0,inner.length).join("/")===inner.join("/");
    const key="w\0"+item.id;if(wraps&&!reported.has(key)){reported.add(key);findings.push({law:"outputs",code:"output-wraps-inputs",severity:"error",subject:id,other:item.id,path,declarations:[...declared(task,"outputs"),...declared(tasks.get(item.id)!,"inputs")]});}
   }
   const own_=inputs.get(id)!;if(own_.positive.some(input=>globsIntersectV1(shape,input))&&!own_.negative.some(negative=>globsIntersectV1(negative,sample))&&!reported.has("s"+path)){reported.add("s"+path);findings.push({law:"outputs",code:"output-feeds-own-input",severity:"warning",subject:id,path,declarations:[...declared(task,"outputs"),...declared(task,"inputs")]});}
   const literal=literalOf(shape),prefix=literal.join("/");if(literal.length===shape.length)continue;
   let low=0,high=sorted.length;while(low<high){const middle=(low+high)>>1;if((sorted[middle] as string)<prefix+"/")low=middle+1;else high=middle;}
   for(let at=low;at<sorted.length&&(prefix===""||sorted[at]!.startsWith(prefix+"/"));at++)if(globsIntersectV1(shape,sorted[at]!.split("/"))){if(!reported.has("p"+path)){reported.add("p"+path);findings.push({law:"outputs",code:"output-parent-of-source",severity:"error",subject:id,path,declarations:declared(task,"outputs")});}break;}
  }
 }
 return findings;
}
/** 🪜️ The preparation completeness law: every recipe names a script that registers its command, a target that runs it, a declared result, and a run publishes exactly that result. */
export async function preparationLawV1(world:GraphLawWorldV1,executor?:GraphLawExecutorV1,signal:AbortSignal=new AbortController().signal):Promise<GraphLawFindingV1[]>{
 const files=new Set(world.files),byRoot=new Map<string,GraphLawProject>(),findings:GraphLawFindingV1[]=[];
 for(const project of world.projects)byRoot.set(project.root,project);
 for(const recipe of world.recipes){
  signal.throwIfAborted();const id=`${recipe.directory}#${recipe.command.join(" ")}`,script=graphLawSegmentsV1(`${recipe.directory}/${recipe.script}`).join("/"),declarations=[{file:recipe.manifest,key:"package.metadata.semio.preparation"}],fail=(code:string,path:string)=>{findings.push({law:"preparation",code,severity:"error",subject:id,path,declarations});};
  if(!files.has(script)){fail("preparation-script-missing",script);continue;}
  if(!(world.scripts[script]??[]).includes(recipe.command[0]!)){fail("preparation-command-unregistered",script);continue;}
  const scriptRoot=script.split("/").slice(0,-1).join("/"),project=byRoot.get(scriptRoot),command=`repo ./📜️script.ts ${recipe.command.join(" ")}`,entry=project&&Object.entries(project.targets).find(([,target])=>target.command===command);
  if(!project||!entry){fail("preparation-target-missing",scriptRoot||".");continue;}
  const [name,target]=entry,declared=(target.outputs??[]).filter(text=>!text.startsWith("!")).map(text=>graphLawSegmentsV1(text,project.root).join("/")),where=`${project.name}:${name}`;
  if(!declared.length){findings.push({law:"preparation",code:"preparation-result-undeclared",severity:"error",subject:id,path:where,declarations:[...declarations,{file:project.manifest,key:`targets.${name}.outputs`}]});continue;}
  if(!executor)continue;
  const published=[...new Set((await executor({id,directory:recipe.directory,script,command:recipe.command,project:project.name,target:name,declared},signal)).map(path=>graphLawSegmentsV1(path).join("/")))].sort(compare),expected=[...new Set(declared)].sort(compare);
  if(published.join("\0")!==expected.join("\0"))findings.push({law:"preparation",code:"preparation-result-mismatch",severity:"error",subject:id,path:published.join(", ")||"nothing",declarations:[...declarations,{file:project.manifest,key:`targets.${name}.outputs`}]});
 }
 return findings;
}
type GraphLawProject=GraphLawProjectV1;
/** ⚖️ Runs the three laws over a world; `changed` limits the blocking findings to cycles and to manifests the caller changed. */
export async function graphLawsV1(world:GraphLawWorldV1,options:Readonly<{executor?:GraphLawExecutorV1;changed?:readonly string[];signal?:AbortSignal;now?:()=>number;cycles?:ReadCycles;preparation?:ReadPreparation;outputs?:ReadOutputs}>={}):Promise<GraphLawReportV1>{
 const now=options.now??(()=>performance.now()),started=now(),signal=options.signal??new AbortController().signal,edges=graphLawEdgesV1(world,signal);
 const cycles=options.cycles?await options.cycles(edges):graphLawCyclesV1(edges);
 const findings=[...cycles.map(cycleFinding),...await (options.outputs??narrowOutputsLawV1)(world,signal),...await (options.preparation??preparationLawV1)(world,options.executor,signal)],changed=options.changed?new Set(options.changed):undefined;
 const blocking=findings.filter(finding=>finding.severity==="error"&&(changed===undefined||finding.law==="cycle"||finding.declarations.some(row=>changed.has(row.file))));
 return{findings,blocking,errors:findings.filter(finding=>finding.severity==="error").length,warnings:findings.filter(finding=>finding.severity==="warning").length,tasks:taskTable(world).size,edges:edges.length,millis:Math.round(now()-started)};
}
const fill=(text:string,values:Readonly<Record<string,string>>):string=>text.replace(/<(\w+)>/gu,(whole,key:string)=>values[key]??whole);
/** 🗣️ Prints a report: one language when given, otherwise English and German side by side (no language is assumed). */
export function formatGraphLawsV1(report:GraphLawReportV1,language?:GraphLawLanguageV1):string[]{
 const languages:readonly GraphLawLanguageV1[]=language?[language]:["en","de"],blocking=new Set(report.blocking),lines:string[]=[],codes=texts.codes as Readonly<Record<string,{detail:Record<GraphLawLanguageV1,string>;fix:Record<GraphLawLanguageV1,string>}>>,edges=texts.edges as Readonly<Record<string,Record<GraphLawLanguageV1,string>>>;
 const show=(finding:GraphLawFindingV1):void=>{
  const row=codes[finding.code]!;
  for(const lang of languages){
   lines.push(`[${texts.labels[finding.severity][lang]}] ${fill(row.detail[lang],{subject:finding.subject,other:finding.other??"",path:finding.path??""})}`);
   for(const edge of finding.cycle?.edges??[])lines.push(`  ${edge.from} ${edges[edge.kind]![lang]} ${edge.to}${edge.via?` (${edge.via})`:""}: ${edge.declarations.map(item=>`${item.file} ${item.key}`).join("; ")}`);
   if(!finding.cycle)for(const item of finding.declarations)lines.push(`  ${texts.labels.declared[lang]} ${item.file} ${item.key}`);
   lines.push(`  ${texts.labels.fix[lang]}: ${row.fix[lang]}`);
  }
 };
 for(const finding of report.findings.filter(item=>blocking.has(item)))show(finding);
 const rest=report.findings.filter(item=>!blocking.has(item));
 if(rest.length){for(const lang of languages)lines.push(texts.labels.outside[lang]);for(const finding of rest)show(finding);}
 if(!report.findings.length)for(const lang of languages)lines.push(texts.labels.clean[lang]);
 for(const lang of languages)lines.push(fill(texts.labels.summary[lang],{errors:String(report.errors),warnings:String(report.warnings),blocking:String(report.blocking.length),millis:String(report.millis)}));
 return lines;
}
const PROJECT="📋️project.json";
function cargoRecipe(text:string):Readonly<{script:string;command:readonly string[]}>|undefined{
 const block=/\[package\.metadata\.semio\.preparation\]\s*\n([\s\S]*?)(?=\n\[|$)/u.exec(text);if(!block)return undefined;
 const script=/^\s*script\s*=\s*"([^"]*)"/mu.exec(block[1]!),command=/^\s*command\s*=\s*\[([^\]]*)\]/mu.exec(block[1]!);
 return script&&command?{script:script[1]!,command:[...command[1]!.matchAll(/"([^"]*)"/gu)].map(match=>match[1]!)}:undefined;
}
function cargoPaths(text:string):Readonly<{name:string;path:string}>[]{
 const out:{name:string;path:string}[]=[];let section="";
 for(const line of text.split("\n")){
  const head=/^\s*\[([^\]]+)\]/u.exec(line);if(head){section=head[1]!;continue;}
  if(section.startsWith("workspace."))continue;
  if(/(^|\.)(dev-|build-)?dependencies$/u.test(section)){const row=/^\s*([\w-]+)\s*=\s*\{[^}]*\bpath\s*=\s*"([^"]+)"/u.exec(line);if(row)out.push({name:row[1]!,path:row[2]!});}
  else{const own=/(?:^|\.)(?:dev-|build-)?dependencies\.([\w-]+)$/u.exec(section),path=own&&/^\s*path\s*=\s*"([^"]+)"/u.exec(line);if(own&&path)out.push({name:own[1]!,path:path[1]!});}
 }
 return out;
}
/** 📖️ Reads the declared tables of a workspace: project manifests, Cargo recipes and path dependencies, the tracked files and git's ignore answer for every declared output. */
export function readGraphLawWorldV1(port:GraphLawPortV1,signal?:AbortSignal):Readonly<{world:GraphLawWorldV1;unreadable:readonly string[]}>{
 const files=port.list(),projects:GraphLawProjectV1[]=[],unreadable:string[]=[],dependencies:{from:string;to:string;file:string;key:string}[]=[],recipes:GraphLawRecipeV1[]=[],scripts:Record<string,readonly string[]>={};
 for(const path of files){
  if(path.startsWith(".🧬semio/")||path.startsWith(".cache/"))continue;signal?.throwIfAborted();const base=posix.basename(path),directory=posix.dirname(path)==="."?"":posix.dirname(path);
  if(base===PROJECT){
   const text=port.read(path);let row:Record<string,unknown>|undefined;try{row=text===undefined?undefined:JSON.parse(text) as Record<string,unknown>;}catch{}
   if(!row||typeof row.name!=="string"){unreadable.push(path);continue;}
   const targets:Record<string,GraphLawTargetV1>={};
   for(const [name,value] of Object.entries((row.targets??{}) as Record<string,Record<string,unknown>>))targets[name]={dependsOn:value.dependsOn as unknown[]|undefined,inputs:value.inputs as unknown[]|undefined,outputs:value.outputs as string[]|undefined,command:typeof (value.options as {command?:unknown}|undefined)?.command==="string"?(value.options as {command:string}).command:undefined};
   projects.push({name:row.name,root:directory,manifest:path,implicitDependencies:row.implicitDependencies as string[]|undefined,namedInputs:row.namedInputs as Record<string,unknown[]>|undefined,targets});
  }else if(base==="Cargo.toml"){
   const text=port.read(path);if(text===undefined)continue;
   for(const row of cargoPaths(text))dependencies.push({from:directory,to:graphLawSegmentsV1(`${directory}/${row.path}`).join("/"),file:path,key:`dependencies.${row.name}`});
   const recipe=cargoRecipe(text);if(recipe){recipes.push({manifest:path,directory,script:recipe.script,command:recipe.command});const script=graphLawSegmentsV1(`${directory}/${recipe.script}`,"").join("/"),source=port.read(script);if(source!==undefined)scripts[script]=[...source.matchAll(/\.register\(\s*"([^"]+)"/gu)].map(match=>match[1]!);}
  }
 }
 let namedInputs:Record<string,unknown[]>={};try{namedInputs=(JSON.parse(port.read("nx.json")??"{}") as {namedInputs?:Record<string,unknown[]>}).namedInputs??{};}catch{}
 const draft:GraphLawWorldV1={projects,namedInputs,dependencies,files,ignored:[],recipes,scripts},set=new Set(files),probes=new Set<string>();
 for(const project of projects)for(const target of Object.values(project.targets))for(const text of target.outputs??[])if(!text.startsWith("!"))for(const shape of shapesOf(text,project.root,set))probes.add(probeOf(shape));
 return{world:{...draft,ignored:port.ignored([...probes].sort(compare))},unreadable};
}
/** 🪢️ The real port: git lists the files, answers the ignore question and names the changed paths. */
export function defaultGraphLawPortV1(root:string):GraphLawPortV1{
 const git=(args:readonly string[],input?:string)=>runToolSyncV1("git",[...args],{cwd:root,maxBuffer:1<<29,encoding:"utf8" as const,...(input===undefined?{}:{input})});
 const ignored=(probes:readonly string[]):string[]=>{
  if(!probes.length)return [];const result=git(["check-ignore","--stdin","-z","--no-index"],probes.join("\0")+"\0");
  if(result.status===0||result.status===1)return result.stdout.split("\0").filter(Boolean);
  if(probes.length===1)return [];const half=probes.length>>1;return [...ignored(probes.slice(0,half)),...ignored(probes.slice(half))];
 };
 return{
  list:()=>{const result=git(["ls-files","-z","-c","-o","--exclude-standard"]);if(result.status!==0)throw new GraphLawUnavailableV1();return result.stdout.split("\0").filter(Boolean);},
  read:path=>{try{return readFileSync(join(root,path),"utf8");}catch{return undefined;}},
  ignored,
  changed:()=>{const result=git(["-c","core.fsmonitor=false","status","--porcelain=v1","-z","--no-renames"]);return result.status===0?result.stdout.split("\0").filter(Boolean).map(row=>row.slice(3)):undefined;},
 };
}
async function observeGraphLawWorld(root:string,scoped:boolean,signal?:AbortSignal){
 const git=(args:readonly string[],input?:string)=>gitV1(args,{cwd:root,signal,maxBuffer:1<<29,...input===undefined?{}:{input}});
 const result=await git(["ls-files","-z","-c","-o","--exclude-standard"]);
 signal?.throwIfAborted();
 if(result.status!==0){
  try{lstatSync(join(root,".git"));}catch(error){if((error as NodeJS.ErrnoException).code==="ENOENT")throw new GraphLawUnavailableV1();throw error;}
  throw Error(result.stderr.trim()||"Git could not list the declared graph tables / Git konnte die deklarierten Graphtabellen nicht auflisten");
 }
 const files=result.stdout.split("\0").filter(Boolean);
 const read=(path:string)=>{try{return readFileSync(join(root,path),"utf8");}catch{return undefined;}};
 let requested:readonly string[]=[];
 const {world,unreadable}=readGraphLawWorldV1({list:()=>files,read,ignored:probes=>{requested=probes;return [];},changed:()=>undefined},signal);
 const ignored=async(probes:readonly string[]):Promise<string[]>=>{
  if(!probes.length)return [];
  const found=await git(["check-ignore","--stdin","-z","--no-index"],probes.join("\0")+"\0");
  signal?.throwIfAborted();
  if(found.status===0||found.status===1)return found.stdout.split("\0").filter(Boolean);
  if(probes.length===1)return [];
  const half=probes.length>>1;
  return [...await ignored(probes.slice(0,half)),...await ignored(probes.slice(half))];
 };
 const checked=await ignored(requested);
 const changed=scoped?await git(["-c","core.fsmonitor=false","status","--porcelain=v1","-z","--no-renames"]):undefined;
 signal?.throwIfAborted();
 return {world:{...world,ignored:checked},unreadable,changed:changed?.status===0?changed.stdout.split("\0").filter(Boolean).map(row=>row.slice(3)):undefined};
}
/** 🚀️ Reads the declared tables of `root` and runs the laws; manifest findings count as blocking errors. */
export async function runGraphLawsV1(root:string,options:Readonly<{port?:GraphLawPortV1;executor?:GraphLawExecutorV1;scoped?:boolean;signal?:AbortSignal;now?:()=>number;cycles?:ReadCycles;preparation?:ReadPreparation;outputs?:ReadOutputs}>={}):Promise<GraphLawReportV1>{
 const {port,signal}=options;
 const {world,unreadable,changed}=port?{...readGraphLawWorldV1(port,signal),changed:options.scoped?port.changed():undefined}:await observeGraphLawWorld(root,options.scoped===true,signal);
 const report=await graphLawsV1(world,{executor:options.executor,changed,signal,now:options.now,cycles:options.cycles,preparation:options.preparation,outputs:options.outputs});
 if(!unreadable.length)return report;
 const extra:GraphLawFindingV1[]=unreadable.map(path=>({law:"manifest",code:"manifest-unreadable",severity:"error",subject:path,declarations:[{file:path,key:"$"}]}));
 return{...report,findings:[...extra,...report.findings],blocking:[...extra,...report.blocking],errors:report.errors+extra.length};
}
