import {AsyncLocalStorage} from "node:async_hooks";
import {lstatSync} from "node:fs";
import type {ResourceLeaseControl} from "../../../../../🔒️leases/🟦️.ts";
import {dirname,isAbsolute,join,relative,resolve,sep} from "node:path";
import {nativeStorageBackendsV1,nativeStorageEnvironmentV1,selectNativeStorageBackendV1,selectAnchoredNativeStorageBackendV1,type NativeStorageBackendDeclarationV1,type NativeStorageSelectionV1} from "../🧭️selection/🟦️.ts";
import type {NativeStorageGeometryV1,NativeStorageOperationsV1,NativeStoragePublicationEnvelopeHandleV1,NativeStoragePublicationEnvelopeV1,NativeStoragePublicationOperationsV1,NativeStoragePublicationOptionsV1} from "./🔌️operations/🟦️.ts";
import {validateJsonSchemaSubset} from "../../../../../../🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
export {nativeStorageBackendsV1,selectNativeStorageBackendV1,type NativeStorageBackendDeclarationV1,type NativeStorageSelectionV1,type NativeStorageGeometryV1,type NativeStorageOperationsV1,type NativeStoragePublicationOperationsV1,type NativeStoragePublicationEnvelopeV1,type NativeStoragePublicationEnvelopeHandleV1,type NativeStoragePublicationOptionsV1};

const refusals=schema.definitions.Protocol.const.refusals;
const operations=new Map<string,NativeStorageOperationsV1>(),geometries=new Map<string,NativeStorageGeometryV1>();
const scoped=new AsyncLocalStorage<NativeStorageSelectionV1>();
const scopedDirectories=new AsyncLocalStorage<readonly Readonly<{directories:readonly string[];selection:NativeStorageSelectionV1}>[]>();
const list=(text:string|undefined)=>text?text.split(",").map(item=>item.trim()).filter(Boolean):undefined;
const fundedDarwinAdapter:NativeStorageBackendDeclarationV1=Object.freeze(schema.definitions.FundedDarwinAdapter.const);
const backingAdapters=Object.freeze([...nativeStorageBackendsV1,fundedDarwinAdapter]);
const declaration=(id:string)=>{const row=backingAdapters.find(item=>item.id===id);if(!row)throw Error("Declared native storage backend required: "+id);return row;};

/** 🔗️ Binds the operations of one declared backend when its adapter module loads; a second, different binding is a wiring fault. */
export function bindNativeStorageOperationsV1(id:string,value:NativeStorageOperationsV1):void{
 declaration(id);if(operations.has(id)&&operations.get(id)!==value)throw Error("Native storage backend adapter bound twice: "+id);
 operations.set(id,Object.freeze(value));
}

/** 📐️ Binds the volume measurements of one declared backend when its implementation module loads. */
export function bindNativeStorageGeometryV1(id:string,value:NativeStorageGeometryV1):void{
 declaration(id);if(geometries.has(id)&&geometries.get(id)!==value)throw Error("Native storage geometry bound twice: "+id);
 geometries.set(id,Object.freeze(value));
}

/** 🎚️ Reads the effective selection: the enclosing scope, then the declared environment variables, then the host platform. */
export function nativeStorageSelectionV1(environment:Readonly<Record<string,string|undefined>>=process.env,platform:string=process.platform):NativeStorageSelectionV1{
 const scope=scoped.getStore(),names=nativeStorageEnvironmentV1,backend=scope?.backend??environment[names.backend],require=scope?.require??list(environment[names.require]),prefer=scope?.prefer??list(environment[names.prefer]);
 return Object.freeze({platform:scope?.platform??platform,...(backend?{backend}:{}),...(require?{require}:{}),...(prefer?{prefer}:{})});
}

/** 🏃️ Runs a body, including everything it awaits, under an explicit selection; concurrent bodies keep their own. */
export function withNativeStorageSelectionV1<T>(selection:NativeStorageSelectionV1,body:()=>T):T{return scoped.run(Object.freeze({...nativeStorageSelectionV1(),...selection}),body);}

/** 📍️ Applies a selection only to the named directories and their descendants, including across asynchronous work. */
export function withNativeStorageSelectionAtV1<T>(directories:readonly string[],selection:NativeStorageSelectionV1,body:()=>T):T{
 if(!directories.length||directories.some(path=>!isAbsolute(path)||path.includes("\0")))throw Error("Absolute native storage selection directories required");
 const frame=Object.freeze({directories:Object.freeze(directories.map(path=>resolve(path))),selection:Object.freeze({...selection})});
 return scopedDirectories.run(Object.freeze([...(scopedDirectories.getStore()??[]),frame]),body);
}
const selectionAt=(directory:string):NativeStorageSelectionV1=>{
 const path=resolve(directory);let selection=nativeStorageSelectionV1();
 for(const frame of scopedDirectories.getStore()??[])if(frame.directories.some(root=>{const local=relative(root,path);return local===""||local!==".."&&!local.startsWith(".."+sep)&&!isAbsolute(local);} ))selection={...selection,...frame.selection};
 return selection;
};

/** 📜️ Declares the backend that the effective selection (completed by the given one) chooses. */
export function selectedNativeStorageDeclarationV1(selection:NativeStorageSelectionV1={}):NativeStorageBackendDeclarationV1{return selectNativeStorageBackendV1({...nativeStorageSelectionV1(),...selection});}

/** 🔌️ Returns the bound operations of a declared backend, or of the selected one. */
export function nativeStorageOperationsV1(id:string=selectedNativeStorageDeclarationV1().id):NativeStorageOperationsV1{
 declaration(id);const value=operations.get(id);if(!value)throw Error(refusals.unbound+": "+id);return value;
}

/** 🔑️ Names the row of every platform-keyed schema table that the selected backend reads on this host. */
export function nativeStorageDispatchKeyV1(selection:NativeStorageSelectionV1={}):"darwin"|"linux"|"win32"{
 const effective={...nativeStorageSelectionV1(),...selection},key=selectNativeStorageBackendV1(effective).dispatch[effective.platform!];
 if(key!=="darwin"&&key!=="linux"&&key!=="win32")throw Error("Declared native storage dispatch key required");return key;
}

/** 🗄️ Names the row of every platform-keyed schema table for the partition stored in a directory on this host. */
export function nativeStorageDispatchKeyAtV1(directory:string,platform:string=selectionAt(directory).platform!):"darwin"|"linux"|"win32"{
 const key=nativeStorageBackendOfDirectoryV1(directory,{platform}).dispatch[platform];
 if(key!=="darwin"&&key!=="linux"&&key!=="win32")throw Error("Declared native storage dispatch key required");return key;
}

/** 🏷️ Names the physical backing file of a declared backend (default: the selected one). */
export function nativeStorageBackingFilenameV1(id?:string):string{return id===undefined?selectedNativeStorageDeclarationV1().backingFilename:declaration(id).backingFilename;}

/** 🧿️ Tells whether the selected backend keeps its partitions as kernel-mounted volumes. */
export function nativeStorageMountedVolumeV1(selection:NativeStorageSelectionV1={}):boolean{return selectedNativeStorageDeclarationV1(selection).capabilities.includes("mounted-volume");}

/** 🗃️ Tells whether the partition stored in a directory is a kernel-mounted volume, by the backing file lying in it (the selected backend when none does). */
export function nativeStorageMountedAtV1(directory:string):boolean{return nativeStorageBackendOfDirectoryV1(directory).capabilities.includes("mounted-volume");}

/** 🌍️ Tells whether any declared backend with kernel-mounted volumes exists on this host, whatever is selected. */
export function nativeStorageHostMountsVolumesV1(platform:string=nativeStorageSelectionV1().platform!):boolean{return nativeStorageBackendsV1.some(row=>row.platforms.includes(platform)&&row.capabilities.includes("mounted-volume"));}

/** ⚓️ Observes every declared anchor without following links; this observation conveys no ownership. */
export function nativeStorageAnchorsV1(directory:string,platform:string|undefined=nativeStorageSelectionV1().platform):readonly string[]{const matches:string[]=[];for(const row of fundedDarwinAdapter.platforms.includes(platform??"")?backingAdapters:nativeStorageBackendsV1){if(matches.includes(row.id))continue;let stat;try{stat=lstatSync(join(directory,row.backingFilename));}catch(error){if((error as NodeJS.ErrnoException).code==="ENOENT")continue;throw error;}if(!stat.isFile()||stat.isSymbolicLink()||stat.nlink!==1)throw Error("Single-link regular Native storage backing required: "+join(directory,row.backingFilename));matches.push(row.id);}return Object.freeze(matches);}

/** 🔎️ Resolves the observed owner, enforcing explicit selection except for a retained retirement. */
export function nativeStorageBackendOfDirectoryV1(directory:string,selection:NativeStorageSelectionV1={},reuse=false):NativeStorageBackendDeclarationV1{const effective={...selectionAt(directory),...selection};return selectAnchoredNativeStorageBackendV1(effective,nativeStorageAnchorsV1(directory,effective.platform),reuse,nativeStorageBackendsV1,backingAdapters);}

const geometryScopes=new AsyncLocalStorage<ReadonlyMap<string,NativeStorageGeometryV1>>();
const geometry=(id:string)=>{declaration(id);const value=geometryScopes.getStore()?.get(id)??geometries.get(id);if(!value)throw Error(refusals.unbound+": "+id);return value;};
/** 🔁️ Runs a body, including everything it awaits, with another adapter answering the volume measurements of one declared backend (the port is the same, a measurement that must not depend on other writers of the host volume is injected here); concurrent bodies keep their own. */
export function withNativeStorageGeometryV1<T>(id:string,value:NativeStorageGeometryV1,body:()=>T):T{declaration(id);return geometryScopes.run(new Map([...(geometryScopes.getStore()??[]),[id,Object.freeze({...value})]]),body);}
const ofImage=(image:string)=>backingAdapters.find(row=>row.backingFilename===image.split(/[\\/]/u).pop())??selectedNativeStorageDeclarationV1();
/** 🧲️ Tells whether the root shows the attached volume of the backing file, by the backend that owns that file. */
export const nativeStorageAttachedV1=(image:string,root:string):boolean=>geometry(ofImage(image).id).attached(image,root);
/** 💻️ Reports the whole-volume capacity of the backend that owns the root's backing file. */
export const nativeStorageFilesystemBytesV1=(root:string,declared:number):number=>geometry(nativeStorageBackendOfDirectoryV1(dirname(root)).id).filesystemBytes(root,declared);
/** 🧮️ Reports the bytes in use below the root by the backend that owns its backing file. */
export const nativeStorageUsedBytesV1=(root:string):number=>geometry(nativeStorageBackendOfDirectoryV1(dirname(root)).id).usedBytes(root);
/** 🧷️ Tells whether a path is the mount point of a volume that any bound backend keeps for a directory. */
export const nativeStorageMountPointV1=(directory:string,path:string):boolean=>[...geometries.values()].some(value=>value.mountPoint(directory,path));
/** 📋️ Lists the mount points of every volume that any bound backend keeps mounted on this host. */
export const nativeStorageMountPointsV1=():readonly string[]=>[...geometries.values()].flatMap(value=>value.mountPoints());
/** ⏏️ Force-detaches one mounted volume through the backend that lists it as mounted. */
export const nativeStorageForceDetachV1=(mountPoint:string):void=>{const owner=[...geometries.values()].find(value=>value.mountPoints().includes(mountPoint));if(!owner)throw Error("Stale Native storage image detach refused: "+mountPoint);owner.forceDetach(mountPoint);};
/** 🧹️ Drops the cached host attachment facts of every bound backend after the physical state changed. */
export const invalidateNativeStorageRostersV1=():void=>{for(const value of geometries.values())value.invalidate();};
/** 🗺️ Tells whether the host still maps the backing file or the volume root of any given directory, by the backend that owns the first directory's backing file. */
export const nativeStorageMappedV1=(directories:readonly string[],control:ResourceLeaseControl):Promise<boolean>=>geometry(nativeStorageBackendOfDirectoryV1(directories[0]!).id).mapped(directories,control);
/** 🪣️ Reports allocation unit and free units of the backend that owns the root's backing file. */
export const nativeStorageSpaceV1=(root:string,declared:number):Readonly<{bsize:number;bavail:number}>=>geometry(nativeStorageBackendOfDirectoryV1(dirname(root)).id).space(root,declared);

/** 🔄️ Observes free units after prior writes using the partition backend and caller cancellation. */
export const nativeStorageFreshSpaceV1=(root:string,declared:number,signal:AbortSignal):Promise<Readonly<{bsize:number;bavail:number}>>=>geometry(nativeStorageBackendOfDirectoryV1(dirname(root)).id).freshSpace(root,declared,signal);

/** 📤️ Returns the publication operations of the backend that owns the backing file in a directory. */
export const nativeStoragePublicationV1=(directory:string):NativeStoragePublicationOperationsV1=>nativeStorageOperationsV1(nativeStorageBackendOfDirectoryV1(directory).id).publication;
/** 🧾️ Lists why a receipt read from a directory is not one: the neutral `PublicationReceipt` core first, then the receipt of the backend that owns the directory; `host` also asks that it was written by this host. */
export const nativeStoragePublicationReceiptViolationsV1=(directory:string,receipt:unknown,options?:Readonly<{host?:boolean}>):readonly string[]=>{
 const core=validateJsonSchemaSubset(schema.definitions.PublicationReceipt,receipt,schema,[]);
 return core.length?core:nativeStoragePublicationV1(directory).receiptViolations(receipt,options);
};
/** ⚓️ Returns the durable publication envelope of the bound backend that keeps one beside its backing. */
export const nativeStoragePublicationEnvelopeV1=():NativeStoragePublicationEnvelopeV1=>{const row=[...operations.values()].find(value=>value.publication.envelope!==undefined);if(!row)throw Error(refusals.unbound+": publication envelope");return row.publication.envelope!;};
