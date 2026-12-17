import{readdirSync,readlinkSync,realpathSync,lstatSync}from"node:fs";
import{isAbsolute,join,resolve}from"node:path";
import schema from"./🧬️schema/🔣️.json"with{type:"json"};

/** 📐️ The schema-declared kinds of claim and the bounds of the symlink walk.
 * @see ./🧬️schema/🔣️.json */
export const IN_USE_POLICY_V1=schema.policy;
const texts=schema.texts,order=IN_USE_POLICY_V1.kinds;
const fill=(template:string,values:Readonly<Record<string,string>>)=>template.replace(/\{([A-Za-z]+)\}/gu,(whole,name)=>values[name]??whole);
/** 🔖️ One claim on a path: what keeps it alive (a live pin, a lease or a symlink consumer), the path it claims and who holds it. */
export type InUseClaimV1=Readonly<{kind:"live-pin"|"lease"|"symlink-consumer";target:string;holder:string}>;
/** ⚖️ The verdict on one path: delete only when nothing claims it; `unknown` keeps it because a source could not be read. */
export type InUseVerdictV1=Readonly<{action:"delete"|"keep";reason:"free"|InUseClaimV1["kind"]|"unknown"}>;
const segments=(path:string):readonly string[]=>{const out:string[]=[];for(const part of path.replace(/\\/gu,"/").split("/")){if(part===""||part===".")continue;if(part==="..")out.pop();else out.push(part);}return out;};
const covers=(outer:readonly string[],inner:readonly string[])=>outer.length<=inner.length&&outer.every((part,index)=>part===inner[index]);
/** 🧭️ Tells whether a path is in use: a claim on the path itself, on anything below it or on a directory above it keeps it; the first kind in the declared order names the claim. Pure and language-agnostic.
 * @see ./🧪️tests/🟦️.ts */
export function inUseVerdictV1(path:string,claims:readonly InUseClaimV1[]):InUseVerdictV1{
 const own=segments(path),hit=new Set(claims.filter(claim=>{const target=segments(claim.target);return covers(target,own)||covers(own,target);}).map(claim=>claim.kind));
 for(const kind of order)if(hit.has(kind as InUseClaimV1["kind"]))return{action:"keep",reason:kind as InUseClaimV1["kind"]};
 return{action:"delete",reason:"free"};
}
/** 🔌️ The three sources of claims: processes and pins that are alive, resource leases, and the symlinks that consume an image. */
export type InUseSourcesV1=Readonly<{livePins():Promise<readonly InUseClaimV1[]>;leases():Promise<readonly InUseClaimV1[]>;consumers():Promise<readonly InUseClaimV1[]>}>;
/** 📚️ The one registry every collector consults before it deletes; a source that cannot be read answers `unknown`, which keeps the path. */
export type InUseRegistryV1=Readonly<{claims():Promise<readonly InUseClaimV1[]|undefined>;verdict(path:string):Promise<InUseVerdictV1>}>;
/** 🏗️ Builds the registry over its three sources; every verdict reads all of them afresh so a claim taken a moment ago still counts. */
export function createInUseRegistryV1(sources:InUseSourcesV1):InUseRegistryV1{
 const claims=async():Promise<readonly InUseClaimV1[]|undefined>=>{try{return(await Promise.all([sources.livePins(),sources.leases(),sources.consumers()])).flat();}catch{return undefined;}};
 return Object.freeze({claims,async verdict(path){const all=await claims();return all===undefined?{action:"keep",reason:"unknown"}:inUseVerdictV1(path,all);}});
}
/** 🛡️ Throws, in both languages, when the path is in use or its claims cannot be read; every collector calls this immediately before each deletion.
 * @see ./🧪️tests/🟦️.ts */
export async function requireNotInUseV1(registry:InUseRegistryV1,path:string):Promise<void>{
 const all=await registry.claims();
 if(all===undefined)throw new Error(fill(texts.unknown.en,{path})+" / "+fill(texts.unknown.de,{path}));
 const verdict=inUseVerdictV1(path,all);if(verdict.action==="delete")return;
 const own=segments(path),claim=all.find(row=>row.kind===verdict.reason&&(covers(segments(row.target),own)||covers(own,segments(row.target))))!;
 const values={path,kind:claim.kind,holder:claim.holder};
 throw new Error(fill(texts.refused.en,values)+" / "+fill(texts.refused.de,values));
}
/** 🔗️ The symlinks below the consumer roots that resolve to a path: each claims the target it points at, so a collector never deletes the image `node_modules` links to. The walk never follows a link and is bounded by the declared depth and entry count (a larger tree throws). */
export async function inUseSymlinkClaimsV1(roots:readonly string[],options:Readonly<{maximumEntries?:number}>={}):Promise<readonly InUseClaimV1[]>{
 const claims:InUseClaimV1[]=[],limit=options.maximumEntries??IN_USE_POLICY_V1.maximumSymlinkEntries;let seen=0;
 const walk=(directory:string,depth:number)=>{
  if(depth>IN_USE_POLICY_V1.maximumSymlinkDepth)return;
  let names:string[];try{names=readdirSync(directory);}catch{return;}
  for(const name of names){
   if(++seen>limit)throw new Error("In-use symlink walk exceeded "+limit+" entries / Symlink-Lauf überschritt "+limit+" Einträge");
   const path=join(directory,name);let row;try{row=lstatSync(path);}catch{continue;}
   if(row.isSymbolicLink()){let target:string;try{target=realpathSync(path);}catch{continue;}claims.push({kind:"symlink-consumer",target:isAbsolute(target)?target:resolve(directory,readlinkSync(path)),holder:path});}
   else if(row.isDirectory())walk(path,depth+1);
  }
 };
 for(const root of roots)walk(root,0);
 return claims;
}

/** 📸️ The claims read once, for the synchronous deleters: a collector takes one snapshot at the start of its pass and asks it before each deletion; `undefined` means a source was unreadable and keeps everything. */
export type InUseSnapshotV1=Readonly<{claims:readonly InUseClaimV1[]|undefined}>;
/** 📸️ Reads every source once into a snapshot. */
export async function inUseSnapshotV1(registry:InUseRegistryV1):Promise<InUseSnapshotV1>{return Object.freeze({claims:await registry.claims()});}
/** 🛡️ The synchronous guard over a snapshot: throws, in both languages, when the path is in use or the snapshot is unreadable; called immediately before each deletion of a path that is not the collector's own temporary. */
export function requireNotInUseInSnapshotV1(snapshot:InUseSnapshotV1,path:string):void{
 const all=snapshot.claims;
 if(all===undefined)throw new Error(fill(texts.unknown.en,{path})+" / "+fill(texts.unknown.de,{path}));
 const verdict=inUseVerdictV1(path,all);if(verdict.action==="delete")return;
 const own=segments(path),claim=all.find(row=>row.kind===verdict.reason&&(covers(segments(row.target),own)||covers(own,segments(row.target))))!;
 const values={path,kind:claim.kind,holder:claim.holder};
 throw new Error(fill(texts.refused.en,values)+" / "+fill(texts.refused.de,values));
}
