import {readdir,realpath,stat} from "node:fs/promises";
import {join,resolve} from "node:path";
import {pathToFileURL} from "node:url";

type SettleInput=Readonly<{stage:string;files:readonly string[];signal:AbortSignal;onEvent?:(text:string)=>void}>;
export const serialSnapshotSettlerV1=(settle:(input:SettleInput&Readonly<{concurrency:number}>)=>Promise<readonly string[]>)=>(input:SettleInput):Promise<readonly string[]>=>settle({...input,concurrency:1});

type Snapshot={root:string;digest:string;id:string;origin:string};
type CaptureRequest={workspace:string;entries:readonly string[];churn:"tolerant";omitGeneratedOutputLinks:true;omitGeneratedDependencyBindingLink:(path:string)=>boolean;signal:AbortSignal;onProgress:()=>void;onEvent:(text:string)=>void};
type Ports={entries:(names:readonly string[],excluded:ReadonlySet<string>)=>readonly string[];excluded:ReadonlySet<string>;dependencyRoot:string;isDependencyLink:(workspace:string,dependencyRoot:string,path:string)=>boolean;capture:<T>(request:CaptureRequest,body:(snapshot:Snapshot)=>Promise<T>)=>Promise<T>;catalog:(root:string)=>Promise<string>;emit:(value:unknown)=>void;report:(text:string)=>void};

export async function captureHandoffV1(workspace:string,signal:AbortSignal,holdMilliseconds:number,ports:Ports):Promise<void>{
 const entries=ports.entries(await readdir(workspace),ports.excluded);
 await ports.capture({workspace,entries,churn:"tolerant",omitGeneratedOutputLinks:true,omitGeneratedDependencyBindingLink:path=>ports.isDependencyLink(workspace,ports.dependencyRoot,path),signal,onProgress:()=>signal.throwIfAborted(),onEvent:ports.report},async snapshot=>{
  signal.throwIfAborted();const catalog=await ports.catalog(snapshot.root),physicalRoot=await realpath(snapshot.root),physicalCatalog=await realpath(catalog);if(!(await stat(physicalCatalog)).isDirectory())throw Error("Captured playground catalog directory required");
  ports.emit({version:1,digest:snapshot.digest,id:snapshot.id,origin:snapshot.origin,root:snapshot.root,physicalRoot,catalog,physicalCatalog,holderPid:process.pid,holdMilliseconds});
  await new Promise<void>(done=>{if(signal.aborted){done();return;}const timer=setTimeout(()=>{signal.removeEventListener("abort",stop);done();},holdMilliseconds);const stop=()=>{clearTimeout(timer);done();};signal.addEventListener("abort",stop,{once:true});});
 });
}

async function main():Promise<void>{
 const workspace=await realpath(process.cwd()),seconds=Number(process.argv[2]??180);if(!Number.isSafeInteger(seconds)||seconds<1||seconds>3600)throw Error("Hold seconds must be an integer from 1 through 3600");
 const load=(path:string)=>import(pathToFileURL(join(workspace,path)).href);
 const framework="🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts",library="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library";
 const [snapshot,settlement,selection,links,paths,layout,playground]=await Promise.all([load(framework),load("🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🔒️lock-settle/🟦️.ts"),load(join(library,"🎛️commands/🛠️dev/📸️cut/🔤️entries/🟦️.ts")),load(join(library,"🎛️commands/🛠️dev/📸️cut/🔗️dependency-stage/🟦️.ts")),load(join(library,"⚡️caching/💾️storage/🔒️enforcement/📦️budget/📂️paths/🟦️.ts")),load(join(library,"⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/📍️layout/🟦️.ts")),load(join(library,"🎛️commands/🛠️dev/🎮️playground/🟦️.ts"))]);
 const rustRoot=paths.repositoryCachePartitionRootDataV1(workspace,"rust"),cargoHome=layout.repositoryCompilerLayoutV1(rustRoot,"prototype").homeDirectory;
 if(!(await stat(cargoHome).catch(()=>null))?.isDirectory()||!(await stat(join(cargoHome,"registry","index")).catch(()=>null))?.isDirectory())throw Error(`Managed Cargo home is not ready: ${cargoHome}`);
 process.env.CARGO_HOME=cargoHome;const controller=new AbortController(),stop=()=>controller.abort();process.once("SIGINT",stop);process.once("SIGTERM",stop);
 process.stderr.write(`Cargo home: ${cargoHome} (directory and index exist; offline settlement will report unresolved locks)\n`);
 try{await captureHandoffV1(resolve(workspace),controller.signal,seconds*1000,{entries:selection.playgroundSourceEntriesV1,excluded:new Set(snapshot.checkoutSnapshotProtocolV1().excludeRootEntries),dependencyRoot:paths.repositoryCachePartitionRootDataV1(workspace,"dependencies"),isDependencyLink:links.isJavascriptDependencyStageLinkV1,capture:(request,body)=>snapshot.withCheckoutSnapshotV1({...request,settle:serialSnapshotSettlerV1(settlement.settleSnapshotCargoLocksV1)},body),catalog:playground.retainedPlaygroundCatalogRootV1,emit:value=>process.stdout.write(JSON.stringify(value)+"\n"),report:text=>process.stderr.write(text+"\n")});}finally{process.removeListener("SIGINT",stop);process.removeListener("SIGTERM",stop);}
}
if(import.meta.main)await main();
