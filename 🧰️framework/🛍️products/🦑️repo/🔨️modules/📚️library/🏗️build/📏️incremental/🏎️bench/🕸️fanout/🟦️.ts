import definition from "./🧬️schema/🔣️.json" with {type:"json"};

export type FanOutDependencyV1=Readonly<{pkg:string;dep_kinds?:readonly Readonly<{kind:string|null}>[]}>;
export type FanOutNodeV1=Readonly<{id:string;deps?:readonly FanOutDependencyV1[];dependencies?:readonly string[]}>;
export type FanOutPackageV1=Readonly<{id:string;name:string;targets:readonly Readonly<{kind:readonly string[];name:string}>[]}>;
export type FanOutMetadataV1=Readonly<{packages:readonly FanOutPackageV1[];workspace_members:readonly string[];resolve:Readonly<{nodes:readonly FanOutNodeV1[]}>|null}>;
export type FanOutDependentV1=Readonly<{name:string;distance:number;fanIn:number;shared:boolean;binaries:readonly string[]}>;
export type FanOutReportV1=Readonly<{version:1;crate:string;found:boolean;shared:boolean;fanIn:number;dependents:readonly FanOutDependentV1[];binaries:readonly Readonly<{crate:string;target:string}>[];counts:Readonly<{dependents:number;binaries:number;shared:number}>}>;

/** 🕸️ The schema of the fan-out report: which dependency kinds count, which targets are binaries and what makes a crate a shared hub; the same document drives this module, the validators of every language and the oracle.
 * @see ./🧬️schema/🔣️.json */
export const fanOutSchemaV1=definition;
/** 📜️ The declared policy: edge kinds, binary kinds, the hub thresholds and the options of `repo bench fanout`. */
export const FANOUT_POLICY_V1=definition.definitions.Policy.const;

const both=(english:string,german:string)=>`${english}\n${german}`;

const edgeCounts=(dependency:FanOutDependencyV1):boolean=>{
 const kinds=dependency.dep_kinds?.length?dependency.dep_kinds.map(row=>row.kind??"normal"):["normal"];
 return kinds.some(kind=>FANOUT_POLICY_V1.edgeKinds.includes(kind));
};

/** 🔄️ The reverse dependency graph of the workspace members: for every member the members that depend on it through a declared edge kind (dev-only edges do not rebuild a binary). */
export function fanOutReverseV1(metadata:FanOutMetadataV1):ReadonlyMap<string,readonly string[]>{
 const members=new Set(metadata.workspace_members),reverse=new Map<string,string[]>();
 for(const node of metadata.resolve?.nodes??[]){
  if(!members.has(node.id))continue;
  const targets=node.deps!==undefined?node.deps.filter(edgeCounts).map(row=>row.pkg):node.dependencies??[];
  for(const target of targets)if(members.has(target)&&target!==node.id){const list=reverse.get(target)??[];list.push(node.id);reverse.set(target,list);}
 }
 return reverse;
}

const closure=(reverse:ReadonlyMap<string,readonly string[]>,start:string):ReadonlyMap<string,number>=>{
 const distance=new Map<string,number>([[start,0]]);let frontier=[start];
 for(let depth=1;frontier.length;depth++){const next:string[]=[];for(const id of frontier)for(const parent of reverse.get(id)??[])if(!distance.has(parent)){distance.set(parent,depth);next.push(parent);}frontier=next;}
 distance.delete(start);return distance;
};

/** 🏷️ Whether a crate is a shared hub: it has at least the declared number of transitive dependents, or one dash or underscore separated token of its name is a declared hub token (value, store). */
export function fanOutSharedV1(name:string,fanIn:number):boolean{
 return fanIn>=FANOUT_POLICY_V1.sharedMinimumDependents||name.toLowerCase().split(/[-_]/u).some(token=>FANOUT_POLICY_V1.sharedNameTokens.includes(token));
}

/** 🧮️ Lists the workspace crates that rebuild when `crate` changes (its transitive dependents with the distance, their own fan-in and whether they are shared hubs), the binary targets among them and the crate itself, sorted by distance then name; an unknown crate is reported as not found. */
export function fanOutV1(metadata:FanOutMetadataV1,crate:string):FanOutReportV1{
 const byId=new Map(metadata.packages.map(row=>[row.id,row])),start=metadata.packages.find(row=>row.name===crate&&metadata.workspace_members.includes(row.id));
 if(start===undefined)return Object.freeze({version:1,crate,found:false,shared:false,fanIn:0,dependents:Object.freeze([]),binaries:Object.freeze([]),counts:Object.freeze({dependents:0,binaries:0,shared:0})});
 const reverse=fanOutReverseV1(metadata),reach=closure(reverse,start.id),binariesOf=(id:string)=>(byId.get(id)?.targets??[]).filter(target=>target.kind.some(kind=>FANOUT_POLICY_V1.binaryKinds.includes(kind))).map(target=>target.name).sort();
 const dependents=[...reach].map(([id,distance])=>{const name=byId.get(id)!.name,fanIn=closure(reverse,id).size;return Object.freeze({name,distance,fanIn,shared:fanOutSharedV1(name,fanIn),binaries:Object.freeze(binariesOf(id))});}).sort((a,b)=>a.distance-b.distance||(a.name<b.name?-1:a.name>b.name?1:0));
 const own=binariesOf(start.id).map(target=>({crate:start.name,target})),binaries=[...own,...dependents.flatMap(row=>row.binaries.map(target=>({crate:row.name,target})))];
 return Object.freeze({version:1,crate,found:true,shared:fanOutSharedV1(start.name,reach.size),fanIn:reach.size,dependents:Object.freeze(dependents),binaries:Object.freeze(binaries.map(row=>Object.freeze(row))),counts:Object.freeze({dependents:dependents.length,binaries:binaries.length,shared:dependents.filter(row=>row.shared).length})});
}

/** 🖨️ Renders the report in one language: the totals, the shared hubs among the dependents first (they are the rebuild amplifiers), then every other dependent and the binaries that relink. */
export function fanOutRenderV1(report:FanOutReportV1,language:"en"|"de"):string{
 const de=language==="de";
 if(!report.found)return de?`Crate nicht im Workspace gefunden: ${report.crate}`:`Crate not found in the workspace: ${report.crate}`;
 const lines=[de?`Neubau-Auffächerung von ${report.crate}${report.shared?" (gemeinsamer Knotenpunkt)":""}: ${report.counts.dependents} abhängige Crates, ${report.counts.binaries} Binärdateien, ${report.counts.shared} gemeinsame Knotenpunkte`:`Rebuild fan-out of ${report.crate}${report.shared?" (shared hub)":""}: ${report.counts.dependents} dependent crates, ${report.counts.binaries} binaries, ${report.counts.shared} shared hubs`];
 const hubs=report.dependents.filter(row=>row.shared),rest=report.dependents.filter(row=>!row.shared);
 if(hubs.length){lines.push("",de?"Gemeinsame Knotenpunkte (Abstand, eigene Abhängige):":"Shared hubs (distance, own dependents):");for(const row of hubs)lines.push(`  * ${row.name} (${row.distance}, ${row.fanIn})`);}
 if(rest.length){lines.push("",de?"Weitere abhängige Crates (Abstand):":"Other dependent crates (distance):");for(const row of rest)lines.push(`  ${row.name} (${row.distance})`);}
 if(report.binaries.length){lines.push("",de?"Neu gelinkte Binärdateien:":"Relinked binaries:");for(const row of report.binaries)lines.push(`  ${row.target} (${row.crate})`);}
 return lines.join("\n");
}

/** 📖️ Parses the output of `cargo metadata`; anything that is not a metadata document is refused in both languages. */
export function fanOutParseV1(text:string):FanOutMetadataV1{
 let value:unknown;
 try{value=JSON.parse(text);}catch{throw Error(both("The cargo metadata output is not JSON","Die Ausgabe von cargo metadata ist kein JSON"));}
 const row=value as Partial<FanOutMetadataV1>;
 if(!Array.isArray(row.packages)||!Array.isArray(row.workspace_members)||!row.resolve||!Array.isArray(row.resolve.nodes))throw Error(both("The cargo metadata output lacks packages, workspace_members or resolve","Der Ausgabe von cargo metadata fehlen packages, workspace_members oder resolve"));
 return row as FanOutMetadataV1;
}
