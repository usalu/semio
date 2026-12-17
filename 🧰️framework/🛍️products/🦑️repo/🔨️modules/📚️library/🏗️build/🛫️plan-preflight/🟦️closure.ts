type TargetV1=Readonly<{dependsOn?:readonly unknown[]}>;
/** 🕸️ The part of the build graph the closure reads. */
export type PreflightGraphV1=Readonly<{projects:Readonly<Record<string,Readonly<{targets:Readonly<Record<string,TargetV1>>}>>>;dependencies:readonly Readonly<{source:string;target:string}>[]}>;
/** 🔗️ What runs before a task: `after` is its transitive `dependsOn` closure as `project:target` ids, `null` when an entry of it (a pattern) could not be resolved. */
export type PreflightClosureV1=ReadonlyMap<string,Readonly<{after:readonly string[]|null}>>;

const identity=(task:string):string=>task.split(":").slice(0,2).join(":"),pattern=/[*{}?!]/u;

/** 🧭️ Resolves the `dependsOn` closure of every root task and of every task it pulls in over the project edges of the graph (`^target`: the same target of the direct dependencies; `project:target`; `target`; objects with `target`, `projects` and `dependencies`) without reading the file system; a task that does not exist is ignored and a pattern marks its closure unknown, so a caller never mistakes an unresolved plan for an empty one. Cycle safe. */
export function planPreflightClosureV1(graph:PreflightGraphV1,roots:readonly string[]):PreflightClosureV1{
 const edges=new Map<string,string[]>();for(const edge of graph.dependencies)edges.set(edge.source,[...edges.get(edge.source)??[],edge.target]);
 const exists=(project:string,target:string):boolean=>graph.projects[project]?.targets[target]!==undefined,direct=new Map<string,Readonly<{deps:readonly string[];unknown:boolean}>>();
 const read=(id:string):Readonly<{deps:readonly string[];unknown:boolean}>=>{
  const known=direct.get(id);if(known!==undefined)return known;
  const [project="",target=""]=id.split(":"),deps=new Set<string>();let unknown=false;
  const add=(projects:readonly string[],names:string):void=>{for(const name of projects)if(exists(name,names))deps.add(name+":"+names);};
  for(const entry of graph.projects[project]?.targets[target]?.dependsOn??[]){
   if(typeof entry==="string"){
    if(pattern.test(entry)){unknown=true;continue;}
    if(entry.startsWith("^"))add(edges.get(project)??[],entry.slice(1));
    else if(entry.includes(":")){const [other="",name=""]=entry.split(":");add([other],name);}
    else add([project],entry);
   }else if(entry!==null&&typeof entry==="object"){
    const row=entry as {target?:unknown;projects?:unknown;dependencies?:unknown};
    if(typeof row.target!=="string"||pattern.test(row.target)){unknown=true;continue;}
    const listed=typeof row.projects==="string"?[row.projects]:Array.isArray(row.projects)?row.projects as unknown[]:[];
    if(listed.some(name=>typeof name!=="string"||pattern.test(name))){unknown=true;continue;}
    const names=listed as string[],own=row.dependencies===true||names.includes("dependencies")?edges.get(project)??[]:[],selves=names.includes("self")||row.projects===undefined&&row.dependencies!==true?[project]:[];
    add([...own,...selves,...names.filter(name=>name!=="self"&&name!=="dependencies")],row.target);
   }else unknown=true;
  }
  const row=Object.freeze({deps:Object.freeze([...deps].sort()),unknown});direct.set(id,row);return row;
 };
 const result=new Map<string,Readonly<{after:readonly string[]|null}>>(),queue=roots.map(identity);
 while(queue.length){
  const id=queue.pop()!;if(result.has(id))continue;
  const after=new Set<string>(),stack=[id];let unknown=false;
  while(stack.length){const current=stack.pop()!,row=read(current);unknown||=row.unknown;for(const next of row.deps)if(!after.has(next)&&next!==id){after.add(next);stack.push(next);}}
  result.set(id,Object.freeze({after:unknown?null:Object.freeze([...after].sort())}));queue.push(...after);
 }
 return result;
}
