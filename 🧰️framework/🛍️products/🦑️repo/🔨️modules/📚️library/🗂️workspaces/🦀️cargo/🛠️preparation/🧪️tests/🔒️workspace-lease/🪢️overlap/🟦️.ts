/** 🔒️ Contract: a Cargo preparation holds the checkout shared and the workspace its selection names, so a build of one workspace never queues behind a peer that holds the custody of another, while two builds of the same workspace still serialize and a peer that holds the whole checkout holds everyone; only a recipe run or a retained batch takes the checkout exclusively. The resource names are proven by the vectors of `../🔣️.json`.
 * @see ../../../🟦️.ts `cargoPreparationResourceV1`, `withPreparedCargoDependencyPairV1` */
import {test,expect} from "bun:test";
import {mkdtempSync,writeFileSync} from "node:fs";
import {dirname,join,resolve} from "node:path";
import {setTimeout as delay} from "node:timers/promises";
import {acquireQueuedResourceLease,type ResourceLeaseControl} from "@semio-tech/process/leases";
import {createIssuedResourceControlV1} from "@semio-tech/process/routing";
import {withBuildTestInvocationV1} from "@semio-tech/process/testing/invocation";
import {repositoryCargoPreparationStorageV1} from "../../../../../../⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🛠️preparation/🟦️.ts";
import {privateRepositoryWorkspaceV1} from "../../../../../../🧪️testing/🧫️private-repository/🟦️.ts";
import {cargoPreparationResourceV1,withPreparedCargoDependencyPairV1} from "../../../🟦️.ts";
import type {CargoPreparationControlV1} from "../../../🎛️control/🟦️.ts";
import {writeLeaseCorpusV1} from "../🧰️corpus.ts";
const repository=await privateRepositoryWorkspaceV1();
const control=(lease:ResourceLeaseControl):CargoPreparationControlV1=>({signal:lease.signal,leaseControl:lease,childBudget:requested=>Math.min(requested,lease.remainingMilliseconds()??requested),childOptions:()=>{throw Error("No recipe runs in this corpus");},advance:async()=>{lease.signal.throwIfAborted();}});

test("Cargo preparation of different workspaces overlaps while two builds of one workspace and a holder of the checkout serialize",()=>withBuildTestInvocationV1(async original=>{
 const output=process.env.SEMIO_TEST_ARTIFACT_DIR;if(!output)throw Error("Explicit artifact storage required");
 const base=mkdtempSync(join(output,"cargo-workspace-lease-")),root=join(base,"workspace");writeLeaseCorpusV1(root);
 const storage={...repositoryCargoPreparationStorageV1(repository.root),directory:join(base,"cp"),leaseDirectory:join(base,"cl")},commands:string[]=[];
 const runner=async(args:string[])=>{const manifest=args[args.indexOf("--manifest-path")+1]!;commands.push(args[0]+" "+manifest);await delay(200);if(args[0]==="update")writeFileSync(join(dirname(resolve(root,manifest)),"Cargo.lock"),"# lease\nversion = 4\n");};
 let sequence=0;
 const run=(manifest:string)=>{const lease=createIssuedResourceControlV1(original,"test:workspace-lease-"+sequence++,180000);return withPreparedCargoDependencyPairV1(storage,root,manifest,lease,runner,async()=>"cargo lease 1.0",control(lease));};
 const hold=(resource:string)=>acquireQueuedResourceLease({directory:storage.leaseDirectory,resource,mode:"exclusive",owner:"independent-holder",signal:new AbortController().signal});
 const settles=(work:Promise<void>)=>{let done=false;void work.then(()=>{done=true;},()=>{done=true;});return()=>done;};

 const workspace=await hold(cargoPreparationResourceV1(root,"Cargo.toml","workspace"));
 try{
  const same=settles(run("Cargo.toml"));
  await run("plugin/Cargo.toml");
  expect(commands.filter(command=>command.endsWith("plugin/Cargo.toml")),"the other workspace prepared while the peer held its own").toEqual(["update plugin/Cargo.toml","fetch plugin/Cargo.toml"]);
  await delay(1500);expect(same(),"the same workspace waits for its holder").toBe(false);
 }finally{workspace.release();}
 const guard=Date.now()+60000;while(Date.now()<guard&&!commands.includes("fetch Cargo.toml"))await delay(50);
 expect(commands.filter(command=>command.endsWith(" Cargo.toml")),"the held workspace ran its pair once released").toEqual(["update Cargo.toml","fetch Cargo.toml"]);

 commands.length=0;
 const checkout=await hold(cargoPreparationResourceV1(root,"Cargo.toml","repository"));
 try{
  const stalled=[settles(run("Cargo.toml")),settles(run("plugin/Cargo.toml"))];
  await delay(1500);expect(stalled.map(done=>done()),"a holder of the checkout holds every workspace").toEqual([false,false]);expect(commands).toEqual([]);
 }finally{checkout.release();}
}),240_000);
