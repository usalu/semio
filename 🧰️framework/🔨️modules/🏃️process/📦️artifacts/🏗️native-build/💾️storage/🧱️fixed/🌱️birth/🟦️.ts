import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import{nativeStorageBackendsV1}from"../../🔌️backends/🧭️selection/🟦️.ts";
import{lstatSync,mkdirSync,readdirSync,realpathSync,renameSync,rmdirSync,statSync}from"node:fs";
import{guardedPartitionMoveV1,partitionNameTakenV1,refusePartitionMoveV1,restorePartitionEntryV1,systemPartitionMovePortsV1,partitionHoldsNoLooseFilesV1,type PartitionMovePortsV1}from"../../../../../🔒️leases/🚚️moves/🟦️.ts";
import{refuseNativeBuildV1}from"../../../📖️texts/🟦️.ts";
import{nativeDirectoryPlaceholderLostV1,nativeDirectoryProtocolV1,observeNativeDirectoryStateV1}from"../../📁️directory/🟦️.ts";
import{basename,dirname,join,sep}from"node:path";

/** 🌱️ Admits an interrupted creation envelope without deriving authority from its payload; the declared sidecars (a recovery ledger an earlier boot left beside the root) never make an anchorless partition live. */
export function nativeFixedIncompleteBirthV1(entries:readonly string[],attached:boolean):boolean{const{entries:expected,sidecars}=schema.definitions.IncompleteBirthRetention.const,rest=entries.filter(name=>!(sidecars as readonly string[]).includes(name));return !attached&&rest.length===expected.length&&rest.every((name,index)=>name===expected[index]);}


/** 🫥️ Whether `path` holds nothing but directories and regular files. */
function nativeFixedPlainTreeV1(path:string):boolean{for(const name of readdirSync(path)){const child=join(path,name),row=lstatSync(child);if(row.isDirectory()&&!row.isSymbolicLink()){if(!nativeFixedPlainTreeV1(child))return false;}else if(!row.isFile()||row.isSymbolicLink())return false;}return true;}

/** 🚧️ Refuses to empty the root of a partition that has a backing but no receipt unless it is exactly an unpublished birth: the entries are the declared members, and the anchor of a directory partition is readable and names the root as its empty placeholder. Attached content, a torn anchor or a further entry means that somebody works in the partition, so it stays in place.
 * @see ../🧪️tests/🌱️birth/🔣️.json */
export function requireNativeFixedUnpublishedEnvelopeV1(directory:string,members:readonly string[],anchored:boolean):void{
 const names=readdirSync(directory),further=names.filter(name=>!members.includes(name)),missing=members.filter(name=>!names.includes(name));
 let state="inactive";if(anchored&&missing.length===0)try{state=observeNativeDirectoryStateV1(directory);}catch(error){state=(error as Error).message;}
 if(further.length>0||missing.length>0||state!=="inactive")throw refuseNativeBuildV1("failed","storage.cache-partition-without-a-receipt-is-in-use-and-stays",{directory,further:further.join(", ")||"-",missing:missing.join(", ")||"-",state});
}

/** 🛟️ Content that writers left below the unmounted root of an unpublished birth (a cargo run writes below `m` while no image is mounted) moves whole into a sibling `<directory>-stranded-<ms>` quarantine so the root is empty again and the birth can be retained; the folder `m` itself stays. While somebody works in the partition, or that cannot be told, the content stays and the call refuses, so no caller goes on as if the root were empty (`own` is the lease the caller holds on the partition); this function does not delete it; the mesh collector may, when space is short and nothing inside was written for an hour. A mounted image, a link or a special entry below the root, a root on another device and an empty root change nothing. Returns the quarantine path or `undefined`.
 * @see ../🧪️tests/🌱️birth/🟦️.ts */
export function quarantineNativeFixedStrayRootV1(directory:string,root:string,attached:boolean,own?:string,stamp:number=Date.now(),ports:PartitionMovePortsV1=systemPartitionMovePortsV1()):string|undefined{if(attached)return undefined;let names:string[];try{const row=lstatSync(root);if(!row.isDirectory()||row.isSymbolicLink()||statSync(root).dev!==statSync(directory).dev)return undefined;names=readdirSync(root);}catch(error){if((error as NodeJS.ErrnoException).code==="ENOENT")return undefined;throw error;}if(!names.length||!nativeFixedPlainTreeV1(root))return undefined;const quarantine=join(dirname(directory),`${basename(directory)}-stranded-${stamp}`);const moved:string[]=[];let made=false;const answer=guardedPartitionMoveV1({from:directory,to:quarantine,own,origin:{step:"quarantineNativeFixedStrayRootV1",cause:"stray-write"},noLooseFiles:partitionHoldsNoLooseFilesV1(directory,schema.definitions.IncompleteBirthRetention.const.sidecars),move:()=>{mkdirSync(quarantine);made=true;for(const name of names){renameSync(join(root,name),join(quarantine,name));moved.push(name);}},back:()=>{for(const name of[...moved]){restorePartitionEntryV1(join(quarantine,name),join(root,name));moved.splice(moved.indexOf(name),1);}if(made)rmdirSync(quarantine);},taken:()=>moved.map(name=>join(root,name)).filter(partitionNameTakenV1)},ports);if(!answer.moved)throw refusePartitionMoveV1(answer);return quarantine;}


/** 🩺️ What one cache partition directory physically holds; the closed input of the verdict, so any language implements the same decision. */
export type NativeFixedPartitionFactsV1=Readonly<{anchor:"absent"|"file"|"other";receipt:"absent"|"file"|"other";root:"absent"|"directory"|"other";rootDevice:"none"|"same"|"other";placeholder:"original"|"lost";holdsRuntime:boolean;alternate:boolean;entries:readonly string[]}>;
/** ⚖️ `open` hands the partition to the strict opener, `rebirth` treats it as unborn and retains it, `retain-mounted` retains it too although the root is another device's mount (the mount follows the rename and ends at the next restart), `refuse-mounted` protects the launcher runtime, and `refuse-protected` preserves another declared backing, a receipt that is no file, an anchor that is no file beside a receipt and a receipt below a foreign mount, because something else may own them. */
export type NativeFixedPartitionVerdictV1="open"|"rebirth"|"retain-mounted"|"refuse-mounted"|"refuse-protected";

/** ⚖️ Decides whether a cache partition in any state is opened, reborn (also when its anchor is intact but neither directory is the original empty placeholder it names: no owner can hold such a partition, the lease check of the writer excludes the rest), retained with its foreign mount or refused; an envelope with another declared backing, a receipt that is no file, an anchor that is no file beside a receipt, or a receipt below a foreign mount is refused because something else may own it. A receipt whose backing is gone and that no mount holds (a retirement that stopped between its backing and its receipt) is an unowned leftover and, like any unprotected envelope without a regular anchor, is retained whole for a new birth.
 * @see ../🧪️tests/🩺️self-heal/🔣️.json */
export function decideNativeFixedPartitionV1(facts:NativeFixedPartitionFactsV1):NativeFixedPartitionVerdictV1{
 if(facts.rootDevice==="other"&&facts.holdsRuntime)return"refuse-mounted";
 if(facts.alternate||facts.receipt==="other"||facts.receipt!=="absent"&&(facts.anchor==="other"||facts.rootDevice==="other"))return"refuse-protected";
 if(facts.rootDevice==="other")return"retain-mounted";
 if(facts.anchor==="file")return facts.placeholder==="lost"?"rebirth":"open";
 return"rebirth";
}

/** 🧭️ The environment variable that relocates the runtime store of the launcher (the registry declares it as `cache.environment`); a seed installed with it set holds its runtime below that directory.
 * @see ../../../../../../../../🛍️products/🦑️repo/🔨️modules/🚀️launcher/🗂️registry/🔣️.json */
export const NATIVE_FIXED_RUNTIME_STORE_VARIABLE_V1="SEMIO_RUNTIME_CACHE";

/** 🧭️ Whether the runtime that executes this code, or the runtime store the launcher was told to use, lies inside the partition `directory`: moving that partition away would remove the runtime an installed launcher without the user-cache fallback execs on the next start. */
export function nativeFixedHoldsRuntimeV1(directory:string,environment:NodeJS.ProcessEnv=process.env,executable:string=process.execPath):boolean{
 const real=(path:string|undefined)=>{if(!path)return undefined;try{return realpathSync(path);}catch{return undefined;}},home=real(directory);
 return home!==undefined&&[executable,environment[NATIVE_FIXED_RUNTIME_STORE_VARIABLE_V1]].map(real).some(path=>path!==undefined&&(path===home||path.startsWith(home+sep)));
}

/** 🔎️ Reads the facts of one partition without following links; a missing member is `absent`. */
export function observeNativeFixedPartitionFactsV1(directory:string,anchor:string,receipt:string,root:string):NativeFixedPartitionFactsV1{
 const kind=(path:string)=>{const row=lstatSync(path,{throwIfNoEntry:false});return row===undefined?"absent":row.isSymbolicLink()?"other":row.isFile()?"file":row.isDirectory()?"directory":"other";},rootKind=kind(root),device=rootKind==="absent"?"none":lstatSync(root).dev===lstatSync(directory).dev?"same":"other",anchorKind=kind(anchor),receiptKind=kind(receipt);
 return Object.freeze({anchor:anchorKind==="directory"?"other":anchorKind,placeholder:anchorKind==="file"&&basename(anchor)===nativeDirectoryProtocolV1().anchor&&nativeDirectoryPlaceholderLostV1(directory)?"lost":"original",receipt:receiptKind==="directory"?"other":receiptKind,root:rootKind==="file"?"other":rootKind,rootDevice:device,holdsRuntime:device==="other"&&nativeFixedHoldsRuntimeV1(directory),alternate:nativeStorageBackendsV1.some(row=>row.backingFilename!==basename(anchor)&&kind(join(directory,row.backingFilename))!=="absent"),entries:Object.freeze(readdirSync(directory).sort())});
}

/** 🩺️ Reads the verdict of one cache partition directory that exists; a mount of another device inside the partition that holds the launcher runtime raises the bilingual refusal naming the path and the operator action; any other foreign mount is `retain-mounted`.
 * @see ../🧪️tests/🩺️self-heal/🟦️.ts */
export function nativeFixedPartitionVerdictV1(directory:string,anchor:string,receipt:string,root:string):Exclude<NativeFixedPartitionVerdictV1,"refuse-mounted"|"refuse-protected">{
 const verdict=decideNativeFixedPartitionV1(observeNativeFixedPartitionFactsV1(directory,anchor,receipt,root));
 if(verdict==="refuse-protected")throw refuseNativeBuildV1("failed","storage.published-fixed-backing-requires-its-original-backend",{directory});
 if(verdict==="refuse-mounted")throw refuseNativeBuildV1("failed","storage.cache-partition-holds-the-runtime-of-the-launcher-and-has-a-mount",{directory,root});
 return verdict;
}
