import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import "../checkout.ts";

test("release capture settles only its staged lock under the issued compiler and registry custody",async()=>{
 const source=readFileSync(new URL("../checkout.ts",import.meta.url),"utf8"),start=source.indexOf("export async function captureFrozenRepoReleaseSourceV1"),end=source.indexOf("\n}",start);
 const code=new Bun.Transpiler({loader:"ts"}).transformSync(source.slice(start,end+2).replace("export async function","async function"));
 const names=["captureCheckoutSnapshotV1","selectNativeSourceFileReaderV1","checkResourceLeaseControl","scopedSnapshotLockSettlerV1","releaseSnapshotLockScopeV1","profileMarkV1","scriptInvocationEnvironment","withRepositoryCompilerStoreV1","readNativeStorageReservationPolicyV1","requireNativeStoragePathV1","acquireQueuedResourceLease","randomBytes","withCompilerWorkspaceSharedWriteV1","stagedCargoLockEnsurerV1","captureOwnedCommandResultV1","settleSnapshotCargoLocksV1"];
 const seen:string[]=[],signal=new AbortController().signal,control={signal},writer={signal},invocation={capabilities:{}},scope={manifests:["cli/Cargo.toml"]},store={environment:{CARGO_HOME:"/store/home"},storage:{backing:{root:"/store"}},control};
 const run=new Function(...names,code+";return captureFrozenRepoReleaseSourceV1")(
  undefined,undefined,()=>{},()=>()=>{throw Error("unowned settler");},()=>scope,()=>{},()=>({}),
  async(_root:string,mode:string,original:unknown,_env:unknown,body:Function)=>{expect(mode).toBe("release");expect(original).toBe(control);seen.push("store");return body(store,control);},
  ()=>({leaseDirectory:"/leases"}),(_root:string,home:string)=>expect(home).toBe("/store/home"),
  async(request:{resource:string;signal:AbortSignal;control:unknown})=>{expect(request.resource).toBe("cargo:registry:/store/home");expect(request.signal).toBe(signal);expect(request.control).toBe(control);seen.push("registry");return {release:()=>seen.push("release")};},
  ()=>({toString:()=>"owner"}),async(_storage:unknown,_dir:unknown,original:unknown,body:Function,operation:string)=>{expect(original).toBe(control);expect(operation).toBe("offline-workspace-lock");seen.push("writer");return body(writer);},
  (cargo:Function)=>async()=>{await cargo(["update","--offline"],"/stage",signal);return "current";},
  async(_program:string,args:string[],cwd:string,options:{env:Record<string,string>;control:unknown})=>{expect(args).toEqual(["update","--offline"]);expect(cwd).toBe("/stage");expect(options.env.CARGO_HOME).toBe("/store/home");expect(options.env.CARGO_NET_OFFLINE).toBe("true");expect(options.control).toBe(writer);seen.push("cargo");return {signal:null,status:0,stdout:"",stderr:""};},
  async(input:{scope:unknown;ensure:Function})=>{expect(input.scope).toBe(scope);await input.ensure();return [];});
 const capture=async(request:{churn:string;settle:Function})=>{expect(request.churn).toBe("tolerant");seen.push("capture");await request.settle({stage:"/stage",files:[],signal});return {digest:"digest",files:1,reused:false,attempts:1};};
 await run("/workspace","cli/Cargo.toml",invocation,control,undefined,capture);
 expect(seen).toEqual(["store","registry","capture","writer","cargo","release"]);
});
