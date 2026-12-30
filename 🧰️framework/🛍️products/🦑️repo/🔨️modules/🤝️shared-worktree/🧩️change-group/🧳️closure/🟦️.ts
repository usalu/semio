/** 🧳️ Closed sets of own edits: edits that refer to each other (import, `mod`, `#[path]`, `include_str!`, manifest path and member) leave together, referenced files before their importers, and each set says what it still lacks.
 * Pure: the tree as it would be with the edits and the parser are given.
 * @see ../🟦️.ts `GroupProblemV1` */
import {missingHalvesV1,referencesV1,type SourceFactsV1,type TreeViewV1} from "../../🧩️missing-half/🟦️.ts";
import type {GroupProblemV1} from "../🟦️.ts";
import policy from "../🧬️schema/🔣️.json";

/** ✏️ One own unsent edit; `before` is the text it replaces, when known. */
export type ClosureEditV1=Readonly<{path:string;created?:boolean;deleted?:boolean;before?:string}>;
export type ClosedSetV1=Readonly<{members:readonly string[];missing:readonly GroupProblemV1[]}>;
export type ClosurePortsV1=Readonly<{view:TreeViewV1;facts:SourceFactsV1;shared?:(path:string)=>boolean;maximum?:number}>;

const byPath=(left:string,right:string):number=>left<right?-1:left>right?1:0;
const MANIFEST=/(?:^|\/)Cargo\.toml$/u;

/** 🕸️ The edits each edit needs: what it refers to among the edits. A manifest needs a listed file only when the reference or the file is new, so a shared manifest does not tie unrelated work together. */
function needsV1(edits:ReadonlyMap<string,ClosureEditV1>,ports:ClosurePortsV1):Map<string,Set<string>>{
 const{view,facts}=ports,known:TreeViewV1={text:path=>view.text(path)??(edits.has(path)?"":undefined)},needs=new Map<string,Set<string>>();
 for(const[path,edit]of edits){
  const after=edit.deleted===true?undefined:view.text(path),own=new Set<string>();
  const now=after===undefined?[]:referencesV1(path,after,known,facts),old=edit.before===undefined?[]:referencesV1(path,edit.before,known,facts);
  for(const target of now){
   const other=edits.get(target);
   if(other===undefined||target===path)continue;
   if(!MANIFEST.test(path)||edit.before===undefined||other.created===true||other.deleted===true||!old.includes(target))own.add(target);
  }
  for(const target of old)if(target!==path&&edits.get(target)?.deleted===true)own.add(target);
  needs.set(path,own);
 }
 return needs;
}

/** 🔁️ The cycles of a graph (Tarjan, without recursion): every node is in exactly one. */
function cyclesV1(nodes:readonly string[],needs:ReadonlyMap<string,ReadonlySet<string>>):string[][]{
 const index=new Map<string,number>(),low=new Map<string,number>(),stack:string[]=[],inside=new Set<string>(),cycles:string[][]=[];
 const enter=(node:string):[string,Iterator<string>]=>{index.set(node,index.size);low.set(node,index.get(node)!);stack.push(node);inside.add(node);return [node,needs.get(node)![Symbol.iterator]()];};
 for(const start of nodes){
  if(index.has(start))continue;
  const work=[enter(start)];
  while(work.length>0){
   const[node,rest]=work.at(-1)!,next=rest.next();
   if(!next.done){
    if(!index.has(next.value))work.push(enter(next.value));
    else if(inside.has(next.value))low.set(node,Math.min(low.get(node)!,index.get(next.value)!));
    continue;
   }
   work.pop();
   const parent=work.at(-1)?.[0];
   if(parent!==undefined)low.set(parent,Math.min(low.get(parent)!,low.get(node)!));
   if(low.get(node)!==index.get(node))continue;
   const cycle=stack.splice(stack.lastIndexOf(node));
   for(const member of cycle)inside.delete(member);
   cycles.push(cycle.sort(byPath));
  }
 }
 return cycles;
}

/** 🪜️ The cycles of one connected group in dependency order: a cycle comes after all it needs; among the free ones created files come first, then by path. */
function orderedV1(cycles:readonly string[][],needs:ReadonlyMap<string,ReadonlySet<string>>,edits:ReadonlyMap<string,ClosureEditV1>):string[][]{
 const of=new Map(cycles.flatMap((cycle,at)=>cycle.map(member=>[member,at] as const))),waits=cycles.map(()=>0),then=cycles.map(()=>new Set<number>());
 cycles.forEach((cycle,at)=>{for(const member of cycle)for(const target of needs.get(member)!){const other=of.get(target)!;if(other!==at&&!then[other]!.has(at)){then[other]!.add(at);waits[at]!++;}}});
 const key=(at:number):string=>`${cycles[at]!.some(member=>edits.get(member)!.created===true)?0:1}${cycles[at]![0]}`;
 const free=cycles.flatMap((_,at)=>waits[at]===0?[at]:[]),ordered:string[][]=[];
 while(free.length>0){
  free.sort((left,right)=>byPath(key(right),key(left)));
  const at=free.pop()!;
  ordered.push(cycles[at]!);
  for(const next of then[at]!)if((waits[next]!-=1)===0)free.push(next);
 }
 return ordered;
}

/** 📮️ One put of the journals: who published this content of a path. */
export type PublishedPutV1=Readonly<{origin:string;path:string;sha256:string}>;
export type MachineEditsV1=Readonly<{origin:string;view:TreeViewV1;edits:readonly (ClosureEditV1&Readonly<{sha256:string}>)[]}>;
export type AuthoredSetsV1=Readonly<{sets:readonly (ClosedSetV1&Readonly<{origin:string}>)[];rivals:readonly Readonly<{origin:string;against:string;members:readonly string[]}>[]}>;

/** 🖋️ The sets of several machines by authorship: a content belongs to the origin that first published it, never to a machine that only holds its bytes, else to the machine that has it unsent.
 * Each author's edits make their own sets; a set that shares a path with the set of an author who published more is a rival version, reported whole and never mixed in. `puts` in journal order. */
export function authoredSetsV1(machines:readonly MachineEditsV1[],puts:readonly PublishedPutV1[],ports:Omit<ClosurePortsV1,"view">):AuthoredSetsV1{
 const authorOf=(path:string,sha256:string):string|undefined=>puts.find(put=>put.path===path&&put.sha256===sha256)?.origin;
 const authors=machines.map(machine=>{const own=machine.edits.filter(edit=>(authorOf(edit.path,edit.sha256)??machine.origin)===machine.origin);return{machine,own,published:own.filter(edit=>authorOf(edit.path,edit.sha256)===machine.origin).length};})
  .sort((left,right)=>right.published-left.published||byPath(left.machine.origin,right.machine.origin));
 const claimed=new Map<string,string>(),sets:(ClosedSetV1&{origin:string})[]=[],rivals=new Map<string,{origin:string;against:string;members:string[]}>();
 for(const{machine,own}of authors)for(const set of closedSetsV1(own,{...ports,view:machine.view})){
  const against=set.members.flatMap(member=>claimed.get(member)??[])[0];
  if(against===undefined){sets.push({origin:machine.origin,...set});for(const member of set.members)claimed.set(member,machine.origin);continue;}
  const key=JSON.stringify([machine.origin,against]),rival=rivals.get(key)??rivals.set(key,{origin:machine.origin,against,members:[]}).get(key)!;
  rival.members.push(...set.members);
 }
 return{sets,rivals:[...rivals.values()].map(rival=>({...rival,members:rival.members.sort(byPath)}))};
}

/** 🧳️ The closed sets of the edits. Edits that refer to each other or wait for the same absent file are one set; a set above the maximum is cut along the dependency order into parts that need only themselves and earlier parts, and a part waits for an earlier one that is incomplete. */
export function closedSetsV1(rows:readonly ClosureEditV1[],ports:ClosurePortsV1):readonly ClosedSetV1[]{
 const edits=new Map([...rows].sort((left,right)=>byPath(left.path,right.path)).map(edit=>[edit.path,edit])),needs=needsV1(edits,ports),maximum=ports.maximum??policy.definitions.ChangeGroupPolicy.const.maximumMembers;
 const lacks=new Map<string,GroupProblemV1[]>();
 for(const row of missingHalvesV1([...edits.values()].flatMap(edit=>edit.deleted===true?[]:[edit.path]),ports.view,ports.facts)){
  if(ports.shared!==undefined&&!ports.shared(row.path))continue;
  const problem={path:row.path,reason:`${row.kind}${row.names.length===0?"":` ${row.names.join(",")}`} <- ${row.importer}`};
  (lacks.get(row.importer)??lacks.set(row.importer,[]).get(row.importer)!).push(problem);
 }
 const parent=new Map<string,string>(),find=(node:string):string=>{let top=node;while(parent.has(top))top=parent.get(top)!;for(let at=node;at!==top;){const next=parent.get(at)!;parent.set(at,top);at=next;}return top;};
 const join=(left:string,right:string):void=>{const a=find(left),b=find(right);if(a!==b)parent.set(a,b);};
 for(const[path,targets]of needs)for(const target of targets)join(path,target);
 const waiting=new Map<string,string>();
 for(const[importer,problems]of lacks)for(const problem of problems){const first=waiting.get(problem.path);if(first===undefined)waiting.set(problem.path,importer);else join(first,importer);}
 const groups=new Map<string,string[][]>();
 for(const cycle of cyclesV1([...edits.keys()],needs)){const top=find(cycle[0]!);(groups.get(top)??groups.set(top,[]).get(top)!).push(cycle);}
 const sets:ClosedSetV1[]=[];
 for(const cycles of [...groups.values()].sort((left,right)=>byPath(left.map(cycle=>cycle[0]!).sort(byPath)[0]!,right.map(cycle=>cycle[0]!).sort(byPath)[0]!))){
  const incomplete=new Set<string>();
  let part:string[]=[];
  const close=(oversized:boolean):void=>{
   if(part.length===0)return;
   const missing=part.flatMap(member=>[...lacks.get(member)??[],...[...needs.get(member)!].filter(target=>incomplete.has(target)).map(target=>({path:target,reason:`waits-for <- ${member}`}))]);
   if(oversized)missing.push({path:part[0]!,reason:"too-large"});
   if(missing.length>0)for(const member of part)incomplete.add(member);
   sets.push({members:part,missing});part=[];
  };
  for(const cycle of orderedV1(cycles,needs,edits)){
   if(part.length+cycle.length>maximum)close(false);
   part.push(...cycle);
   if(cycle.length>maximum)close(true);
  }
  close(false);
 }
 return sets;
}
