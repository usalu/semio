/** 🛂️ Refuses unknown project and target names from the catalogue alone, so a misspelt name fails in milliseconds instead of after a capacity booking or a graph rebuild.
 * @see ./🧪️tests/🟦️.ts */
import{readFileSync}from"node:fs";
import{join}from"node:path";
export interface DeclaredTargetsV1{readonly names:readonly string[];readonly complete:boolean}
export interface BuildNameCatalogueV1{readonly projects:readonly string[];readonly targets?:readonly string[];readonly declared?:Readonly<Record<string,DeclaredTargetsV1>>}
export interface UnknownBuildNameV1{readonly kind:"project"|"target";readonly name:string;readonly suggestions:readonly string[]}

function distance(left:string,right:string):number{
 const row=Array.from({length:right.length+1},(_,index)=>index);
 for(let i=1;i<=left.length;i++){let diagonal=row[0]!;row[0]=i;for(let j=1;j<=right.length;j++){const above=row[j]!;row[j]=Math.min(above+1,row[j-1]!+1,diagonal+(left[i-1]===right[j-1]?0:1));diagonal=above}}
 return row[right.length]!;
}

/** 🔎️ Names the closest catalogue entries: at most three, each within a quarter of the given name length, between two and four edits. */
export function closeBuildNamesV1(name:string,candidates:readonly string[]):string[]{
 const limit=Math.min(4,Math.max(2,Math.floor(name.length/4)));
 return candidates.map(candidate=>({candidate,distance:distance(name,candidate)})).filter(row=>row.distance<=limit).sort((a,b)=>a.distance-b.distance||a.candidate.localeCompare(b.candidate)).slice(0,3).map(row=>row.candidate);
}

const literal=(name:string)=>name.length>0&&!/[*?\[\]{}()\\]/u.test(name)&&!name.startsWith("tag:")&&!name.startsWith("!");
function values(args:readonly string[],names:readonly string[]):string[]{
 const out:string[]=[];
 for(let index=0;index<args.length&&args[index]!=="--";index++){
  const argument=args[index]!;
  for(const name of names){
   const long=name.length>1?"--"+name:"-"+name;
   if(argument===long){const next=args[index+1];if(next!==undefined&&!next.startsWith("-")){out.push(...next.split(",").filter(Boolean));index++}}
   else if(argument.startsWith(long+"=")||name.length===1&&argument.startsWith(long+"="))out.push(...argument.slice(long.length+1).split(",").filter(Boolean));
  }
 }
 return out;
}

/** 📋️ Lists every literal project and target name of a task invocation that the catalogue does not know: a target is checked against the targets its own project declares when those are known and complete, else against the global target names when given. */
export function unknownBuildNamesV1(args:readonly string[],catalogue:BuildNameCatalogueV1):UnknownBuildNameV1[]{
 const projects=new Set(catalogue.projects),rows:UnknownBuildNameV1[]=[];
 const add=(kind:"project"|"target",name:string,known:readonly string[])=>{if(!rows.some(row=>row.kind===kind&&row.name===name))rows.push({kind,name,suggestions:closeBuildNamesV1(name,known)})};
 const checkProject=(name:string)=>{if(literal(name)&&!projects.has(name))add("project",name,catalogue.projects)};
 const checkTargets=(names:readonly string[],owners:readonly string[])=>{
  const declared=owners.map(owner=>catalogue.declared?.[owner]);
  const known=owners.length>0&&declared.every(row=>row?.complete===true)?[...new Set(declared.flatMap(row=>row!.names))]:catalogue.targets;
  if(known===undefined)return;
  const set=new Set(known);
  for(const name of names)if(literal(name)&&!set.has(name))add("target",name,known);
 };
 const head=args.slice(0,args.includes("--")?args.indexOf("--"):undefined);
 if(head[0]==="run"&&head[1]!==undefined&&!head[1].startsWith("-")){
  const parts=head[1].split(":");
  if(parts.length>=2&&parts.length<=3&&parts.every(Boolean)){checkProject(parts[0]!);checkTargets([parts[1]!],projects.has(parts[0]!)?[parts[0]!]:[])}
 }else if(head[0]==="run-many"||head[0]==="exec"){
  const all=head.some(argument=>argument==="--all"||argument.startsWith("--all=")),named=all?[]:values(head,["projects","p"]);
  for(const name of named)checkProject(name);
  checkTargets(values(head,["targets","target","t"]),named.length>0&&named.every(name=>literal(name)&&projects.has(name))?named:[]);
 }
 return rows;
}

const texts={
 en:(row:UnknownBuildNameV1)=>`Unknown ${row.kind} "${row.name}"${row.suggestions.length?`; did you mean ${row.suggestions.map(name=>`"${name}"`).join(", ")}?`:"."}`,
 de:(row:UnknownBuildNameV1)=>`${row.kind==="project"?"Unbekanntes Projekt":"Unbekanntes Ziel"} "${row.name}"${row.suggestions.length?`; meinten Sie ${row.suggestions.map(name=>`"${name}"`).join(", ")}?`:"."}`,
};

/** 🚫️ Throws one bilingual refusal naming every unknown name with its close matches; the languages are listed in English then German because no default language is assumed. */
export function refuseUnknownBuildNamesV1(args:readonly string[],catalogue:BuildNameCatalogueV1):void{
 const rows=unknownBuildNamesV1(args,catalogue);
 if(rows.length===0)return;
 throw Object.assign(new Error(`${rows.map(texts.en).join(" ")} / ${rows.map(texts.de).join(" ")}`),{code:"unknown-name",unknown:rows});
}

/** 🏷️ Fills the declared targets of the literal projects an invocation names, one owner inference each and nothing else, so the target check needs no graph; an owner that cannot be read leaves its entry out and the check falls back to the graph. */
export async function withDeclaredTargetsV1(root:string,args:readonly string[],catalogue:BuildNameCatalogueV1):Promise<BuildNameCatalogueV1>{
 const head=args.slice(0,args.includes("--")?args.indexOf("--"):undefined),names=new Set<string>();
 if(head[0]==="run"&&head[1]!==undefined&&!head[1].startsWith("-"))names.add(head[1].split(":")[0]!);
 else if((head[0]==="run-many"||head[0]==="exec")&&!head.some(argument=>argument==="--all"||argument.startsWith("--all=")))for(const name of values(head,["projects","p"]))names.add(name);
 const known=[...names].filter(name=>literal(name)&&catalogue.projects.includes(name)).slice(0,8);
 if(known.length===0)return catalogue;
 let registry:{owners:{name:string;root:string;manifest:string;packages?:string[]}[];catalogProviders:{consumerRoots:string[]}[]};
 try{registry=JSON.parse(readFileSync(join(root,"📋️build-owners.json"),"utf8"))}catch{return catalogue}
 const {ownerDeclaredTargetNamesV1}=await import("../../🕸️graph/📥️inference/🟨️.mjs"),declared:Record<string,DeclaredTargetsV1>={};
 for(const name of known){
  const owner=registry.owners.find(row=>row.name===name||row.packages?.includes(name));
  if(owner===undefined)continue;
  try{declared[name]=await ownerDeclaredTargetNamesV1(owner as never,registry as never,{workspaceRoot:root})}catch{}
 }
 return {...catalogue,declared};
}

/** 📖️ Reads the project names the owner registry declares, which is a small static file that needs neither a graph nor capacity. */
export function readBuildNameCatalogueV1(root:string):BuildNameCatalogueV1|undefined{
 try{
  const registry=JSON.parse(readFileSync(join(root,"📋️build-owners.json"),"utf8")) as {owners:{name:string;packages?:string[]}[]};
  return {projects:registry.owners.flatMap(owner=>[owner.name,...owner.packages??[]])};
 }catch{return undefined}
}
