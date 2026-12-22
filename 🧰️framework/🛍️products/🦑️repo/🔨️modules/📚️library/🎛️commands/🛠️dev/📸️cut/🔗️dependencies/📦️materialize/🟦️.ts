import {createHash} from "node:crypto";
import schema from "./🧬️.json" with {type:"json"};

/** 🧾️ One portable dependency tree entry and the exact installed data it names. */
export type MaterializationRowV1=readonly [path:string,kind:"directory"|"file"|"link",value:string,size:number,mode:number];

/** 🔏️ Seals a complete, strictly ordered portable tree projection. */
export function materializationDigestV1(rows:readonly MaterializationRowV1[]):string{
 const hash=createHash("sha256"),maximum=schema.$defs.Policy.const.maximumPathCharacters;let previous:Buffer|undefined;
 for(const row of rows){
  if(!Array.isArray(row)||row.length!==5)throw Error("Closed dependency materialization row required");
  const [path,kind,value,size,mode]=row;
  if(typeof path!=="string"||path.length===0||path.length>maximum||path.includes("\0")||path.includes("\\")||path.startsWith("/")||path.split("/").some(part=>part===""||part==="."||part===".."))throw Error("Canonical relative dependency path required");
  if(typeof value!=="string"||value.includes("\0")||!Number.isSafeInteger(size)||size<0||!Number.isSafeInteger(mode)||mode<0||mode>4095)throw Error("Closed dependency materialization value required");
  if(kind==="directory"?(value!==""||size!==0):kind==="file"?!/^[a-f0-9]{64}$/u.test(value):kind==="link"?(value.length===0||size!==0||mode!==0):true)throw Error("Exact dependency entry required");
  const key=Buffer.from(path);if(previous!==undefined&&Buffer.compare(previous,key)>=0)throw Error("Unique ordered dependency entries required");previous=key;hash.update(JSON.stringify(row)+"\n");
 }
 return hash.digest("hex");
}

/** 📐️ A complete content and link projection measured while its caller holds the source. */
export async function inspectMaterializationTreeV1(root:string,maximumEntries:number,checkpoint:()=>void):Promise<Readonly<{rows:readonly MaterializationRowV1[];digest:string;bytes:number;files:number}>>{
 if(!Number.isSafeInteger(maximumEntries)||maximumEntries<1||typeof checkpoint!=="function")throw Error("Bounded dependency tree inspection required");
 const {lstat,open,readdir,readlink}=await import("node:fs/promises"),{constants}=await import("node:fs"),{join}=await import("node:path"),rows:MaterializationRowV1[]=[];let bytes=0,files=0;
 const stable=(a:import("node:fs").BigIntStats,b:import("node:fs").BigIntStats)=>a.dev===b.dev&&a.ino===b.ino&&a.mode===b.mode&&a.nlink===b.nlink&&a.size===b.size&&a.mtimeNs===b.mtimeNs&&a.ctimeNs===b.ctimeNs;
 const visit=async(path:string,relative:string,device:bigint|undefined):Promise<void>=>{
  checkpoint();if(path.length>schema.$defs.Policy.const.maximumPathCharacters)throw Error("Bounded dependency path required");const before=await lstat(path,{bigint:true});if(device!==undefined&&before.dev!==device)throw Error("Single dependency image required");
  if(relative&&rows.length>=maximumEntries)throw Error("Dependency entry capacity exceeded");
  if(before.isDirectory()){
   if(relative)rows.push([relative,"directory","",0,Number(before.mode&0o7777n)]);
   const names=await readdir(path);names.sort((a,b)=>Buffer.compare(Buffer.from(a),Buffer.from(b)));
   for(const name of names){if(!name||name==="."||name===".."||/[\\/\0]/u.test(name))throw Error("Canonical dependency entry required");await visit(join(path,name),relative?relative+"/"+name:name,before.dev);}
  }else if(before.isSymbolicLink()){
   if(!relative)throw Error("Physical dependency root required");const target=await readlink(path);rows.push([relative,"link",target,0,0]);
  }else if(before.isFile()){
   if(!relative)throw Error("Physical dependency root required");const handle=await open(path,constants.O_RDONLY|(constants.O_NOFOLLOW??0)|(constants.O_NONBLOCK??0));
   try{
    if(!stable(before,await handle.stat({bigint:true})))throw Error("Stable dependency file required");const hash=createHash("sha256"),buffer=Buffer.allocUnsafe(262144);let offset=0;
    for(;;){checkpoint();const {bytesRead}=await handle.read(buffer,0,buffer.length,offset);if(bytesRead===0)break;hash.update(buffer.subarray(0,bytesRead));offset+=bytesRead;if(!Number.isSafeInteger(offset))throw Error("Bounded dependency file required");}
    if(BigInt(offset)!==before.size||!stable(before,await handle.stat({bigint:true})))throw Error("Stable complete dependency file required");bytes+=offset;if(!Number.isSafeInteger(bytes))throw Error("Bounded dependency extent required");files++;rows.push([relative,"file",hash.digest("hex"),offset,Number(before.mode&0o7777n)]);
   }finally{await handle.close();}
  }else throw Error("Physical dependency entry required");
  if(!stable(before,await lstat(path,{bigint:true})))throw Error("Stable dependency tree required");
 };
 await visit(root,"",undefined);rows.sort((a,b)=>Buffer.compare(Buffer.from(a[0]),Buffer.from(b[0])));return Object.freeze({rows:Object.freeze(rows),digest:materializationDigestV1(rows),bytes,files});
}

/** 🧬️ A ready generation whose source stays under the enclosing dependency owner. */
export type MaterializationSourceV1=Readonly<{root:string;generation:string;digest:string;entries:number;bytes:number;files:number;verify:()=>Promise<unknown>}>;

/** 📏️ Measures exact ready generations before charging their full logical extent. */
export async function inspectMaterializationSourcesV1(generations:ReadonlyMap<string,Readonly<{generation:string;verify:()=>Promise<Readonly<{entries:number;files:number;sha256:string}>>}>>,checkpoint:()=>void,uniqueFiles?:Map<string,number>):Promise<readonly MaterializationSourceV1[]>{
 const {realpath}=await import("node:fs/promises"),{basename}=await import("node:path"),result:MaterializationSourceV1[]=[];
 for(const [path,owner] of generations){
  checkpoint();const root=await realpath(path),prefix=basename(root);if(!/^[a-f0-9]{64}$/u.test(owner.generation)||prefix!==owner.generation.slice(0,20))throw Error("Exact ready dependency generation required");
  const shape=await owner.verify(),observed=await inspectMaterializationTreeV1(root,shape.entries,checkpoint);
  if(observed.rows.length+1!==shape.entries||observed.files!==shape.files)throw Error("Complete dependency generation required");if(uniqueFiles)collectMaterializationFileSizesV1(observed.rows,uniqueFiles);await owner.verify();
  result.push(Object.freeze({root,generation:owner.generation,digest:observed.digest,entries:observed.rows.length,bytes:observed.bytes,files:observed.files,verify:owner.verify}));
 }
 result.sort((a,b)=>a.generation.localeCompare(b.generation));if(new Set(result.map(row=>row.generation)).size!==result.length)throw Error("Distinct ready dependency generations required");return Object.freeze(result);
}

/** 🪞️ Copies the held generations and verifies every byte and redirected link before use. */
export async function materializeDependencySourcesV1(sources:readonly MaterializationSourceV1[],workspace:string,overlay:string,directory:string,checkpoint:()=>void,mode:"source"|"dedupe"|"full"="full"):Promise<Readonly<{relocations:ReadonlyMap<string,string>;generations:readonly Readonly<{generation:string;prefix:string;digest:string;entries:number;bytes:number}>[]}>>{
 const {chmod,copyFile,lstat,mkdir,realpath,readlink,stat,symlink}=await import("node:fs/promises"),{constants}=await import("node:fs"),{dirname,isAbsolute,join,relative,resolve,sep}=await import("node:path");
 const inside=(root:string,path:string)=>{const part=relative(root,path);return part===""||part!==".."&&!part.startsWith(".."+sep)&&!isAbsolute(part)?part:undefined;};
 if(!["source","dedupe","full"].includes(mode))throw Error("Closed dependency copy mode required");const live=await realpath(workspace),held=await realpath(overlay),out=resolve(directory),relocations=new Map<string,string>(),copies=new Map<string,string>();
 await mkdir(out,{recursive:false});const facts=await lstat(out);if(!facts.isDirectory()||facts.isSymbolicLink()||await realpath(out)!==out)throw Error("Physical owned dependency destination required");
 for(const source of sources){const target=join(out,source.generation.slice(0,20));if(relocations.has(source.root)||[...relocations.values()].includes(target))throw Error("Distinct dependency destinations required");relocations.set(source.root,target);}
 for(const source of sources){
  checkpoint();await source.verify();const current=await inspectMaterializationTreeV1(source.root,source.entries+1,checkpoint);
  if(current.digest!==source.digest||current.rows.length!==source.entries||current.bytes!==source.bytes)throw Error("Held dependency generation changed before copying");
  const destination=relocations.get(source.root)!;await mkdir(destination,{mode:0o700});
  for(const row of current.rows){
   checkpoint();const from=join(source.root,...row[0].split("/")),to=join(destination,...row[0].split("/"));if(from.length>schema.$defs.Policy.const.maximumPathCharacters||to.length>schema.$defs.Policy.const.maximumPathCharacters)throw Error("Bounded dependency copy path required");
   if(row[1]==="directory"){await mkdir(to,{mode:0o700});continue;}if(row[1]==="link")continue;
   const key=JSON.stringify([row[2],row[3],row[4]]),previous=copies.get(key),cloned=mode==="source"||mode==="dedupe"&&previous!==undefined,donor=mode==="dedupe"&&previous!==undefined?previous:from,flags=constants.COPYFILE_EXCL|(cloned?constants.COPYFILE_FICLONE_FORCE:0);
   await copyFile(donor,to,flags);await chmod(to,row[4]);const made=await lstat(to,{bigint:true});if(!made.isFile()||made.isSymbolicLink()||made.nlink!==1n)throw Error("Fresh physical dependency file required");if(cloned){const prior=await lstat(donor,{bigint:true});if(prior.dev!==made.dev||prior.ino===made.ino)throw Error("Distinct same-volume dependency clone required");}if(!previous)copies.set(key,to);
  }
 }
 const completed:Readonly<{generation:string;prefix:string;digest:string;entries:number;bytes:number}>[]=[];
 for(const source of sources){
  checkpoint();await source.verify();const current=await inspectMaterializationTreeV1(source.root,source.entries+1,checkpoint);
  if(current.digest!==source.digest||current.rows.length!==source.entries||current.bytes!==source.bytes)throw Error("Held dependency generation changed");
  const destination=relocations.get(source.root)!,expected:MaterializationRowV1[]=[];
  for(const row of current.rows){
   checkpoint();if(row[1]!=="link"){expected.push(row);continue;}
   const sourceLink=join(source.root,...row[0].split("/")),target=await realpath(sourceLink);let mapped:string|undefined,allowed:string|undefined;
   for(const [from,to] of relocations){const part=inside(from,target);if(part!==undefined){mapped=join(to,part);allowed=to;break;}}
   if(mapped===undefined){const part=inside(live,target);if(part===undefined||part.split(sep)[0]===".cache")throw Error("Dependency link target outside owned roots "+JSON.stringify({generation:source.generation.slice(0,20),entry:row[0],target}));mapped=join(held,part);allowed=held;}
   const physical=await realpath(mapped);if(inside(allowed!,physical)===undefined)throw Error("Dependency link escaped owned destination");
   const destinationLink=join(destination,...row[0].split("/")),value=relative(dirname(destinationLink),physical);try{await lstat(destinationLink);throw Error("Fresh dependency link required");}catch(error){if((error as NodeJS.ErrnoException).code!=="ENOENT")throw error;}
   const kind=(await stat(physical)).isDirectory()?(process.platform==="win32"?"junction":"dir"):"file";await symlink(value,destinationLink,kind);if(await realpath(destinationLink)!==physical)throw Error("Exact relocated dependency link required");expected.push([row[0],"link",await readlink(destinationLink),0,0]);
  }
  for(const row of [...current.rows].reverse())if(row[1]==="directory")await chmod(join(destination,...row[0].split("/")),row[4]);
  const expectedDigest=materializationDigestV1(expected),actual=await inspectMaterializationTreeV1(destination,source.entries+1,checkpoint);
  if(actual.digest!==expectedDigest||actual.rows.length!==source.entries||actual.bytes!==source.bytes)throw Error("Exact copied dependency tree required");
  const final=await inspectMaterializationTreeV1(source.root,source.entries+1,checkpoint);if(final.digest!==source.digest||final.bytes!==source.bytes)throw Error("Held dependency generation changed during copying");await source.verify();
  completed.push(Object.freeze({generation:source.generation,prefix:source.generation.slice(0,20),digest:actual.digest,entries:source.entries,bytes:source.bytes}));
 }
 return Object.freeze({relocations,generations:Object.freeze(completed)});
}

/** 📜️ One authenticated closed projection of the copied ready generations. */
export type MaterializationReceiptV1=Readonly<{version:1;generations:readonly Readonly<{generation:string;prefix:string;digest:string;entries:number;bytes:number}>[]}>;

/** 🔎️ Checks every relocated tree against the parent-authenticated receipt. */
export async function verifyMaterializationReceiptV1(value:unknown,directory:string,checkpoint:()=>void):Promise<void>{
 const {lstat,realpath,readdir}=await import("node:fs/promises"),{join,resolve}=await import("node:path"),object=value as Record<string,unknown>;
 if(!object||typeof object!=="object"||Array.isArray(object)||Object.keys(object).sort().join(",")!=="generations,version"||object.version!==1||!Array.isArray(object.generations))throw Error("Closed dependency receipt required");
 const root=resolve(directory),facts=await lstat(root);if(!facts.isDirectory()||facts.isSymbolicLink()||await realpath(root)!==root)throw Error("Physical dependency receipt root required");
 const names=await readdir(root),expected:string[]=[];let previous="";
 for(const value of object.generations){
  checkpoint();const row=value as Record<string,unknown>;
  if(!row||typeof row!=="object"||Array.isArray(row)||Object.keys(row).sort().join(",")!=="bytes,digest,entries,generation,prefix"||typeof row.generation!=="string"||!/^[a-f0-9]{64}$/u.test(row.generation)||row.generation<=previous||typeof row.prefix!=="string"||row.prefix!==row.generation.slice(0,20)||typeof row.digest!=="string"||!/^[a-f0-9]{64}$/u.test(row.digest)||typeof row.entries!=="number"||!Number.isSafeInteger(row.entries)||row.entries<1||typeof row.bytes!=="number"||!Number.isSafeInteger(row.bytes)||row.bytes<0)throw Error("Closed ordered dependency generation receipt required");
  previous=row.generation;expected.push(row.prefix);const path=join(root,row.prefix),entry=await lstat(path);if(!entry.isDirectory()||entry.isSymbolicLink()||await realpath(path)!==path)throw Error("Physical copied generation required");
  const actual=await inspectMaterializationTreeV1(path,Number(row.entries)+1,checkpoint);
  if(actual.rows.length!==row.entries||actual.bytes!==row.bytes||actual.digest!==row.digest)throw Error("Authenticated dependency generation changed");
 }
 if(names.length!==expected.length||names.some(name=>!expected.includes(name)))throw Error("Exact dependency generation set required");
}

/** 🧮️ Groups only equal content, size and mode for destination-volume cloning. */
export function collectMaterializationFileSizesV1(rows:readonly MaterializationRowV1[],files:Map<string,number>):void{
 materializationDigestV1(rows);for(const row of rows)if(row[1]==="file")files.set(JSON.stringify([row[2],row[3],row[4]]),row[3]);
}

/** 🧭️ Closes selected ready generations over every witnessed provider, refusing missing or excessive owners. */
export async function collectMaterializationClosureV1(seeds:readonly string[],maximum:number,providers:(generation:string)=>Promise<readonly string[]>):Promise<readonly string[]>{
 if(!Number.isSafeInteger(maximum)||maximum<1||typeof providers!=="function")throw Error("Bounded dependency provider closure required");
 const pattern=new RegExp(schema.$defs.ProviderPrefix.pattern,"u"),seen=new Set<string>(),pending=[...seeds];
 while(pending.length){const generation=pending.pop()!;if(!pattern.test(generation))throw Error("Exact dependency provider prefix required");if(seen.has(generation))continue;if(seen.size>=maximum)throw Error("Dependency provider closure capacity exceeded");seen.add(generation);const edges=await providers(generation);if(!Array.isArray(edges))throw Error("Complete dependency provider links required");for(const edge of edges){if(typeof edge!=="string"||!pattern.test(edge))throw Error("Exact dependency provider prefix required");if(!seen.has(edge))pending.push(edge);}}
 return Object.freeze([...seen].sort());
}

/** 🎯️ Selects held runtime endpoints and closes their issued owners over all physical provider links. */
export async function selectMaterializationSourcesV1(bindings:ReadonlyMap<string,string>,workspace:string,snapshot:string,providers:Readonly<{root:string;maximum:number;acquire:(prefix:string)=>Promise<Readonly<{root:string;generation:string;verify:()=>Promise<Readonly<{entries:number;files:number;sha256:string}>>}>>}>,checkpoint:()=>void):Promise<ReadonlyMap<string,Readonly<{generation:string;verify:()=>Promise<Readonly<{entries:number;files:number;sha256:string}>>}>>>{
 const {lstat,readdir,realpath,stat}=await import("node:fs/promises"),{basename,dirname,isAbsolute,join,relative,resolve,sep}=await import("node:path"),live=await realpath(workspace),lexical=resolve(workspace),held=await realpath(snapshot),store=await realpath(providers.root),pattern=new RegExp(schema.$defs.ProviderPrefix.pattern,"u");
 const within=(root:string,path:string)=>{const part=relative(root,path);return part===""||part!==".."&&!part.startsWith(".."+sep)&&!isAbsolute(part)?part:undefined;};
 const prefixOf=(path:string):string|undefined=>{const part=within(store,path);if(part===undefined||part==="")return;const prefix=part.split(sep)[0]!;if(!pattern.test(prefix))throw Error("Exact dependency provider directory required");return prefix;};
 const counterpart=async(path:string,optional:boolean):Promise<boolean>=>{try{const physical=await realpath(path),facts=await stat(physical);if(within(held,physical)===undefined||!facts.isDirectory())throw Error("Captured dependency endpoint escaped its runtime");return true;}catch(error){if(optional&&(error as NodeJS.ErrnoException).code==="ENOENT")return false;throw error;}};
 const seeds=new Set<string>();
 for(const [source,target] of bindings){
  checkpoint();const offset=within(lexical,resolve(source));if(offset===undefined||basename(offset)!=="node_modules")throw Error("Original dependency endpoint required");
  if(!await counterpart(join(held,dirname(offset)),true))continue;
  const physical=await realpath(target),prefix=prefixOf(physical);if(!prefix)throw Error("Owned dependency endpoint target required");seeds.add(prefix);
 }
 const owners=new Map<string,Awaited<ReturnType<typeof providers.acquire>>>();
 const closure=await collectMaterializationClosureV1([...seeds],providers.maximum,async prefix=>{
  checkpoint();const owner=await providers.acquire(prefix),shape=await owner.verify();owners.set(prefix,owner);const edges=new Set<string>();let count=0;const seen=new Set<string>();
  const walk=async(path:string,device:bigint|undefined):Promise<void>=>{
   checkpoint();const before=await lstat(path,{bigint:true});if(device!==undefined&&before.dev!==device)throw Error("Single dependency provider volume required");if(++count>shape.entries)throw Error("Dependency provider entry capacity exceeded");
   if(before.isDirectory()){
    const key=String(before.dev)+":"+String(before.ino);if(seen.has(key))throw Error("Disjoint dependency provider directories required");seen.add(key);
    for(const name of await readdir(path)){if(!name||name==="."||name===".."||/[\\/\0]/u.test(name))throw Error("Canonical dependency provider entry required");await walk(join(path,name),before.dev);}
   }else if(before.isSymbolicLink()){
    const target=await realpath(path),provider=prefixOf(target);
    if(provider)edges.add(provider);else{const part=within(live,target);if(part===undefined||part.split(sep)[0]===".cache")throw Error("Dependency provider link outside owned roots "+JSON.stringify({generation:prefix,entry:relative(owner.root,path),target}));try{const captured=await realpath(join(held,part));if(within(held,captured)===undefined)throw Error("Captured provider target escaped");}catch(error){if((error as NodeJS.ErrnoException).code==="ENOENT")throw Error("Captured provider workspace target missing "+JSON.stringify({generation:prefix,entry:relative(owner.root,path),target}));throw error;}}
   }else if(!before.isFile())throw Error("Physical dependency provider entry required");
   const after=await lstat(path,{bigint:true});if(before.dev!==after.dev||before.ino!==after.ino||before.mode!==after.mode||before.nlink!==after.nlink||before.size!==after.size||before.mtimeNs!==after.mtimeNs||before.ctimeNs!==after.ctimeNs)throw Error("Stable dependency provider entry required");
  };
  await walk(owner.root,undefined);if(count!==shape.entries)throw Error("Complete dependency provider inventory required");await owner.verify();return [...edges];
 });
 const selected=new Map<string,Readonly<{generation:string;verify:()=>Promise<Readonly<{entries:number;files:number;sha256:string}>>}>>();for(const prefix of closure){const owner=owners.get(prefix);if(!owner)throw Error("Pinned dependency provider required");selected.set(owner.root,Object.freeze({generation:owner.generation,verify:owner.verify}));}return selected;
}
