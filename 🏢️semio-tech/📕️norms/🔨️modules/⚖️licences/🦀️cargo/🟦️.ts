import {randomBytes} from "node:crypto";
import {mkdtemp,rm} from "node:fs/promises";
import {existsSync,readFileSync} from "node:fs";
import {join} from "node:path";
import {closePlanningV1} from "../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🦀️cargo-closure/🕸️planning/🟦️.ts";
import type {ResourceLeaseControl} from "../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import type {ScriptInvocation} from "../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {normsCrateNotices,type NormsNotice} from "../🟦️.ts";

/** 📋️ Resolves selected roots in one named workspace against its held lock and target. */
export function prepareNormsCargoNoticeMetadataV1(sourceRoot:string,workspaceRelative:string,target:string,packages:readonly string[],environment:Readonly<Record<string,string|undefined>>,directory:string,signal:AbortSignal):string[]{
  if(!packages.length)throw Error("Selected Norms packages required for Cargo notices");
  const manifest=join(sourceRoot,workspaceRelative,"Cargo.toml");
  const planning=closePlanningV1({root:sourceRoot,cwd:sourceRoot,directory,signal,environment,args:["check","--locked","--manifest-path",manifest,...packages.flatMap(name=>["-p",name])]});
  if(planning.kind!=="closed")throw Error(planning.notice);
  const args=planning.arguments(["metadata","--format-version","1","--locked","--offline","--filter-platform",target,"--manifest-path",manifest]);
  if(!args)throw Error("Locked Norms Cargo metadata arguments required");
  return args;
}

/** 📋️ Resolves the selected Norms roots against their held lock for the shipped WASI target. */
export function prepareNormsHubNoticeMetadataV1(sourceRoot:string,packages:readonly string[],environment:Readonly<Record<string,string|undefined>>,directory:string,signal:AbortSignal):string[]{
  return prepareNormsCargoNoticeMetadataV1(sourceRoot,"🌎️hub","wasm32-wasip2",packages,environment,directory,signal);
}

const frameworkPackages=["semio-framework-surface-component","semio-framework-editor-component","semio-framework-canvas-font-assets"] as const;
const graphPackages=["semio-os-node-graph-component"] as const;
type NoticeGroup=Readonly<{workspace:string;target:string;packages:readonly string[]}>;

/** 🧾️ Reads registry license files while the active compiler store holds their shared lease. */
async function collectNormsCargoGroupsV1(workspace:string,sourceRoot:string,groups:readonly NoticeGroup[],standard:boolean,invocation:ScriptInvocation,control:ResourceLeaseControl):Promise<readonly NormsNotice[]>{
  const [{captureOwnedCommandV1},{acquireQueuedResourceLease},{scriptInvocationEnvironment},{withRepositoryCompilerStoreV1},{withCompilerWorkspaceSharedWriteV1},{repositoryLeaseDirectoryV1}]=await Promise.all([
    import("../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️execution/🟦️.ts"),
    import("../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts"),
    import("../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts"),
    import("../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🟦️.ts"),
    import("../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/📏️capacity/🟦️.ts"),
    import("../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/💾️storage/🟦️.ts"),
  ]);
  return withRepositoryCompilerStoreV1(workspace,"release",control,scriptInvocationEnvironment(invocation,process.env),async(store,active)=>{
    const home=store.environment.CARGO_HOME;
    if(!home)throw Error("Managed Cargo home required for Norms notices");
    const directory=repositoryLeaseDirectoryV1(workspace);
    const registry=await acquireQueuedResourceLease({directory,resource:"cargo:registry:"+home,mode:"shared",sharedCohort:true,owner:randomBytes(8).toString("base64url"),signal:active.signal,control:active});
    try{
      return await withCompilerWorkspaceSharedWriteV1(store.storage,directory,active,async writer=>{
        const temporary=await mkdtemp(join(store.captureDirectory,"notices-"));
        const environment={...store.environment,RUSTC:store.toolchain.rustc,CARGO_NET_OFFLINE:"true",RUSTC_WRAPPER:"",RUSTC_WORKSPACE_WRAPPER:"",CARGO_BUILD_RUSTC_WRAPPER:"",CARGO_BUILD_RUSTC_WORKSPACE_WRAPPER:"",CARGO_UNSTABLE_FEATURE_UNIFICATION:"true",CARGO_RESOLVER_FEATURE_UNIFICATION:"selected"};
        try{
          const notices:NormsNotice[]=[];
          for(const [index,group] of groups.entries()){
            const args=prepareNormsCargoNoticeMetadataV1(sourceRoot,group.workspace,group.target,group.packages,environment,join(temporary,String(index)),writer.signal);
            const metadata=await captureOwnedCommandV1(store.toolchain.cargo,args,sourceRoot,{control:writer,env:environment,output:{maximumBytes:256*1024*1024,maximumLines:65536}});
            notices.push(...normsCrateNotices(JSON.parse(metadata),group.packages));
          }
          if(standard){
            const sysroot=(await captureOwnedCommandV1(store.toolchain.rustc,["--print","sysroot"],sourceRoot,{control:writer,env:environment,output:{maximumBytes:16384,maximumLines:16}})).trim();
            if(!sysroot)throw Error("Managed Rust sysroot required for Norms notices");
            const directory=join(sysroot,"share/doc/rust/licenses");
            notices.push({group:"Rust",name:"Rust standard library",version:"",licence:"MIT OR Apache-2.0",texts:["MIT.txt","Apache-2.0.txt"].filter(file=>existsSync(join(directory,file))).map(file=>({file,text:readFileSync(join(directory,file),"utf8")}))});
          }
          return notices;
        }finally{await rm(temporary,{recursive:true,force:true});}
      },"offline-workspace-lock");
    }finally{registry.release();}
  });
}

/** 🧾️ Reads selected Hub notices under the managed compiler and registry leases. */
export async function collectNormsHubNoticesV1(workspace:string,sourceRoot:string,packages:readonly string[],invocation:ScriptInvocation,control:ResourceLeaseControl):Promise<readonly NormsNotice[]>{
  return collectNormsCargoGroupsV1(workspace,sourceRoot,[{workspace:"🌎️hub",target:"wasm32-wasip2",packages}],false,invocation,control);
}

/** 🧾️ Reads all shipped Rust notices and the pinned compiler's standard-library texts. */
export async function collectNormsReleaseNoticesV1(workspace:string,sourceRoot:string,packages:readonly string[],invocation:ScriptInvocation,control:ResourceLeaseControl):Promise<readonly NormsNotice[]>{
  return collectNormsCargoGroupsV1(workspace,sourceRoot,[{workspace:"🌎️hub",target:"wasm32-wasip2",packages},{workspace:"🧰️framework",target:"wasm32-unknown-unknown",packages:frameworkPackages},{workspace:"",target:"wasm32-unknown-unknown",packages:graphPackages}],true,invocation,control);
}
