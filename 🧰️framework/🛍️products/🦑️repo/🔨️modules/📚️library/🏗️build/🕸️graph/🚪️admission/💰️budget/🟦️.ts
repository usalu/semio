import {createHash} from "node:crypto";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};
import {closeBuildOwnerAdmissionV1,type BuildGraphSelectionV1,type BuildOwnerRegistryV1,type BuildOwnerAdmissionV1} from "../🟦️.ts";
import { refuseBuildV1 } from "../../../📖️texts/🟦️.ts";

/** 📇️ One owner as its manifest declares it: project dependencies, task prerequisites, generated producers. */
export interface DeclaredOwnerV1{name:string;dependencies:string[];targets:Record<string,unknown[]>;generated?:Record<string,string[]>}
/** 🔗️ One admitting edge of a scope: `from` is `owner:target` or `selection`. */
export interface ScopeEdgeV1{from:string;to:string;kind:"selection"|"task"|"caret"}
/** 🔏️ The authority of one named scope: the owners and edges the declarations reach, sealed under the digest of the declaration index and the selected tasks. */
export interface ScopeAuthorityV1{digest:string;owners:string[];tasks:string[];edges:ScopeEdgeV1[]}
/** 📊️ The verdict of a budget: the numbers and the owners responsible. */
export interface ScopeBudgetVerdictV1{target:string;owners:number;limit:number;over:number;kinds:Record<string,number>;heavy:{owner:string;admitted:number;via:string[]}[]}
/** 🧱️ One file of a source boundary read. */
export interface SourceRowV1{file:string;bytes:number;lines:number;features?:string[]}
/** 🧱️ One failed source-boundary rule with its margin (value minus limit). */
export interface BoundaryFailureV1{file:string;rule:"bytes"|"lines"|"feature";value:number|string;limit:number|string;margin:number}

const sha=(value:unknown)=>createHash("sha256").update(JSON.stringify(value)).digest("hex");
const split=(task:string)=>{const at=task.lastIndexOf(":");return[task.slice(0,at),task.slice(at+1)] as const;};

/** 🧾️ The content-addressed declaration index: owners in canonical order under one digest, so equal declarations are one index. */
export function declarationIndexV1(owners:readonly DeclaredOwnerV1[]):{digest:string;owners:Map<string,DeclaredOwnerV1>}{
 const sorted=[...owners].sort((a,b)=>a.name<b.name?-1:a.name>b.name?1:0);
 return{digest:sha(sorted.map(o=>[o.name,[...o.dependencies].sort(),Object.entries(o.targets).sort(([a],[b])=>a<b?-1:1),Object.entries(o.generated??{}).sort(([a],[b])=>a<b?-1:1)])),owners:new Map(sorted.map(o=>[o.name,o]))};
}

const prerequisites=(owner:DeclaredOwnerV1,target:string):{task:string;kind:"task"|"caret"}[]=>{
 const rows:{task:string;kind:"task"|"caret"}[]=[];
 for(const entry of owner.targets[target]??[]){
  if(typeof entry==="string"){
   if(entry.startsWith("^"))for(const dependency of owner.dependencies)rows.push({task:dependency+":"+entry.slice(1),kind:"caret"});
   else rows.push({task:entry.includes(":")?entry:owner.name+":"+entry,kind:"task"});
  }else if(entry&&typeof entry==="object"&&"target" in entry){
   const row=entry as {target:string;projects?:string|string[];dependencies?:boolean},caret=row.dependencies===true,projects=caret?owner.dependencies:row.projects===undefined?[owner.name]:typeof row.projects==="string"?[row.projects]:row.projects;
   for(const project of projects)rows.push({task:project+":"+row.target,kind:caret?"caret":"task"});
  }
 }
 for(const producer of owner.generated?.[target]??[])rows.push({task:producer,kind:"task"});
 return rows;
};

/** 🏭️ The exact prerequisite-producer index: for every task of the index, the tasks that produce what it consumes; `^` prerequisites on a dependency that lacks the target produce nothing. */
export function producerIndexV1(index:{owners:Map<string,DeclaredOwnerV1>}):Record<string,string[]>{
 const result:Record<string,string[]>={};
 for(const owner of index.owners.values())for(const target of Object.keys(owner.targets).sort())result[owner.name+":"+target]=[...new Set(prerequisites(owner,target).map(row=>row.task).filter(task=>{const[name,t]=split(task);return index.owners.get(name)?.targets[t]!==undefined;}))].sort();
 return result;
}

/** 🛂️ Issues the authority of a scope from the declarations alone, never from an observation: the owner and its selected children are the owners the selected tasks reach. */
export function issueScopeAuthorityV1(index:{digest:string;owners:Map<string,DeclaredOwnerV1>},tasks:readonly string[]):ScopeAuthorityV1{
 const owners=new Set<string>(),seen=new Set<string>(),edges:ScopeEdgeV1[]=[],queue:string[]=[];
 const reach=(task:string,from:string,kind:ScopeEdgeV1["kind"])=>{
  const[name]=split(task);if(!index.owners.has(name))throw refuseBuildV1("invalid","graph.unknown-canonical-build-owner",{name:String(name)});
  edges.push({from,to:task,kind});owners.add(name);
  if(!seen.has(task)){seen.add(task);queue.push(task);}
 };
 for(const task of [...tasks].sort())reach(task,"selection","selection");
 for(let at=0;at<queue.length;at++){
  const task=queue[at]!,[name,target]=split(task),owner=index.owners.get(name)!;
  if(owner.targets[target]===undefined)continue;
  for(const row of prerequisites(owner,target))reach(row.task,task,row.kind);
 }
 const sorted=[...tasks].sort();
 return{digest:sha([index.digest,sorted]),owners:[...owners].sort(),tasks:sorted,edges};
}

/** 📊️ Compares a scope with its declared budget; the verdict names the numbers and the owners whose edges admit the most others. */
export function judgeScopeBudgetV1(target:string,scope:ScopeAuthorityV1,limit:number):ScopeBudgetVerdictV1{
 const kinds:Record<string,number>={},by=new Map<string,Set<string>>(),via=new Map<string,Set<string>>();
 for(const edge of scope.edges){
  kinds[edge.kind]=(kinds[edge.kind]??0)+1;
  const from=edge.from==="selection"?"selection":split(edge.from)[0],to=split(edge.to)[0];
  if(from!==to){if(!by.has(from))by.set(from,new Set());by.get(from)!.add(to);if(!via.has(from))via.set(from,new Set());via.get(from)!.add(edge.to);}
 }
 const heavy=[...by].map(([owner,set])=>({owner,admitted:set.size,via:[...via.get(owner)!].sort().slice(0,5)})).sort((a,b)=>b.admitted-a.admitted||(a.owner<b.owner?-1:1)).slice(0,8);
 return{target,owners:scope.owners.length,limit,over:Math.max(0,scope.owners.length-limit),kinds,heavy};
}

/** 📖️ The budget declared for a named target, undefined when it has none. A row with `aggregate` (the `project:target` names it orders) derives its limit as the sum of the limits of those names, each its own declared row or the default ceiling, so an aggregate can never drift from its prerequisites; a cycle of aggregates is refused. */
export function declaredBudgetV1(target:string,rows:readonly {project:string;target:string;owners?:number;aggregate?:readonly string[]}[]=schema.budgets as any,fallback:number=schema.defaultOwners,path:readonly string[]=[]):number|undefined{
 const row=rows.find(row=>row.project+":"+row.target===target);
 if(row===undefined)return undefined;
 if(row.aggregate===undefined)return row.owners;
 if(path.includes(target))throw Error("Acyclic aggregate budget rows required: "+[...path,target].join(" > "));
 return row.aggregate.reduce((total,name)=>total+(declaredBudgetV1(name,rows,fallback,[...path,target])??fallback),0);
}

/** 🗣️ Renders the declared text of the schema in both languages. */
export function sayBudgetV1(key:keyof typeof schema.texts,values:Record<string,string|number>):{en:string;de:string}{
 const fill=(text:string)=>text.replace(/\{(\w+)\}/g,(_,name)=>String(values[name]));
 return{en:fill(schema.texts[key].en),de:fill(schema.texts[key].de)};
}

/** 🚫️ Refuses a closure over its budget with the numbers and the edges responsible; used as the `budget.refuse` of the admission walk, which names the same verdict from its own trace. */
export function refuseOverBudgetV1(verdict:ScopeBudgetVerdictV1):Error{
 const text=sayBudgetV1("over",{target:verdict.target,owners:verdict.owners,limit:verdict.limit,over:verdict.over,kinds:JSON.stringify(verdict.kinds),heavy:verdict.heavy.map(row=>`${row.owner} ${row.admitted}`+(row.via.length===0?"":` via ${row.via.join(",")}`)).join("; ")});
 return Object.assign(Error(text.en+"\n"+text.de),{code:"scope-budget-exceeded" as const,verdict});
}

/** 🧱️ One pass over every source row against the declared limits: every failure at once (file, rule, value, limit, margin), then the tightest margin of the rows that pass. */
export function sourceBoundaryPreflightV1(rows:readonly SourceRowV1[],limits:{bytes?:number;lines?:number;features?:readonly string[]}):{failures:BoundaryFailureV1[];tightest:number|undefined}{
 const failures:BoundaryFailureV1[]=[];let tightest:number|undefined;
 const note=(margin:number)=>{if(margin>=0&&(tightest===undefined||margin<tightest))tightest=margin;};
 for(const row of rows){
  for(const rule of["bytes","lines"] as const){const limit=limits[rule];if(limit===undefined)continue;if(row[rule]>limit)failures.push({file:row.file,rule,value:row[rule],limit,margin:row[rule]-limit});else note(limit-row[rule]);}
  if(limits.features)for(const feature of row.features??[])if(!limits.features.includes(feature))failures.push({file:row.file,rule:"feature",value:feature,limit:limits.features.join(","),margin:1});
 }
 failures.sort((a,b)=>a.file<b.file?-1:a.file>b.file?1:a.rule<b.rule?-1:a.rule>b.rule?1:String(a.value)<String(b.value)?-1:1);
 return{failures,tightest};
}

/** 🔬️ The verdict of a running admission walk from its own trace (`kinds` count the owners by the edge that first admitted them, `top` the heaviest admitters), so the walk refuses at the pass that crosses the budget instead of after the closure is whole. */
export const verdictFromTraceV1=(target:string,trace:{owners:number;kinds:Record<string,number>;top:{owner:string;admitted:number;via:string[]}[]},limit:number):ScopeBudgetVerdictV1=>({target,owners:trace.owners,limit,over:Math.max(0,trace.owners-limit),kinds:trace.kinds,heavy:trace.top.map(row=>({...row,via:[...row.via]}))});

/** 🎯️ The budget of a selection: undefined for the whole graph; otherwise the declared rows of its `project:target` names summed, and the schema default as the one shared ceiling when any name has no row. Owner selections without targets are named `project:*`. */
export function budgetOfSelectionV1(selection:BuildGraphSelectionV1,rows:readonly {project:string;target:string;owners?:number;aggregate?:readonly string[]}[]=schema.budgets as any,fallback:number=schema.defaultOwners):{target:string;limit:number}|undefined{
 if(selection.kind==="all")return undefined;
 const names=selection.kind==="tasks"||selection.kind==="closure"?(selection.kind==="tasks"?selection.tasks:selection.roots).map(task=>task.project+":"+task.target):selection.projects.flatMap(project=>(selection.targets??["*"]).map(target=>project+":"+target));
 const declared=names.map(name=>declaredBudgetV1(name,rows,fallback)),sum=declared.reduce<number>((total,value)=>total+(value??0),0);
 return{target:names.join(" "),limit:Math.max(sum,declared.includes(undefined)?fallback:0)};
}

/** 🛡️ The `budget` argument of `closeBuildOwnerAdmissionV1` for a selection: refuses at the pass that crosses the limit with the typed bilingual verdict of the walk's own trace. */
export function scopeBudgetGuardV1(selection:BuildGraphSelectionV1,rows?:readonly {project:string;target:string;owners?:number;aggregate?:readonly string[]}[],fallback?:number):{limit:number;refuse:(trace:{owners:number;kinds:Record<string,number>;top:{owner:string;admitted:number;via:string[]}[]})=>never}|undefined{
 const budget=budgetOfSelectionV1(selection,rows,fallback);
 return budget===undefined?undefined:{limit:budget.limit,refuse:trace=>{throw refuseOverBudgetV1(verdictFromTraceV1(budget.target,trace,budget.limit));}};
}

/** 🧮️ Closes the owners of a selection with the budget guard of that selection always applied, so no caller can walk without it. */
export function admitSelectedBuildOwnersV1(selection:BuildGraphSelectionV1,registry:BuildOwnerRegistryV1,inspect:Parameters<typeof closeBuildOwnerAdmissionV1>[2],report?:Parameters<typeof closeBuildOwnerAdmissionV1>[3],declares?:Parameters<typeof closeBuildOwnerAdmissionV1>[4],trace?:Parameters<typeof closeBuildOwnerAdmissionV1>[5],width?:Parameters<typeof closeBuildOwnerAdmissionV1>[6],seal?:Parameters<typeof closeBuildOwnerAdmissionV1>[8],heavy?:Parameters<typeof closeBuildOwnerAdmissionV1>[9]):Promise<BuildOwnerAdmissionV1>{
 return closeBuildOwnerAdmissionV1(selection,registry,inspect,report,declares,trace,width,scopeBudgetGuardV1(selection),seal,heavy);
}
