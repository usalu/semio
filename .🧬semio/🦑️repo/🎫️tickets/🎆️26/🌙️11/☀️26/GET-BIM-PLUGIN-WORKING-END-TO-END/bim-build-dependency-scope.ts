import assert from "node:assert/strict";
import { dirname,join } from "node:path";
import { readCheckoutSnapshotTableV1,type CheckoutSnapshotBindingV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import { checkResourceLeaseControl,type ResourceLeaseControl } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import { requireBoundedWorkspaceBindingPathsV1,requirePinnedWorkspaceBindingsV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/📸️cut/🔗️dependencies/🟦️.ts";
import { withShortLandSourceOverlayV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/📸️cut/🪟️overlay/📏️short/🟦️.ts";
import { inspectMaterializationSourcesV1,materializeDependencySourcesV1,selectMaterializationSourcesV1,verifyMaterializationReceiptV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/📸️cut/🔗️dependencies/📦️materialize/🟦️.ts";
import { deriveBimFirstPartyLinksV1,type BimPrivateWorkspaceV1 } from "./bim-private-workspace.ts";
import { bindBimBuildLaneV1 } from "./bim-build-dependency-projection.ts";

type Scope=Readonly<{
  bindings:ReadonlyMap<string,string>;
  providers:Parameters<typeof selectMaterializationSourcesV1>[3];
  ownership:Parameters<typeof deriveBimFirstPartyLinksV1>[1];
  control:ResourceLeaseControl;
}>;
type Projector=Readonly<{
  link:(workspace:string,lane:string)=>Promise<void>;
  bindings:(lane:string,signal?:AbortSignal)=>Promise<readonly CheckoutSnapshotBindingV1[]>;
}>;

/** 🗂️ Reads historical dependency coordinates from the exact authenticated source rows. */
export async function readBimSourceDependencyLinksV1(source:string,checkpoint:()=>void){
  const oldLinks:string[]=[];
  const table=await readCheckoutSnapshotTableV1(source);
  for(const chunk of table.textChunks()){
    checkpoint();
    for(const line of chunk.split("\n")){
      const [kind,path]=line.split("\t");
      if(kind==="l"&&path?.split("/").at(-1)==="node_modules")oldLinks.push(path);
    }
  }
  return oldLinks;
}

/** 🧰 Funds one candidate provider copy and holds the exact projection across native execution. */
export async function withBimBuildDependencyProjectionV1<T>(owned:BimPrivateWorkspaceV1,scope:Scope,body:(projection:Projector)=>Promise<T>):Promise<T>{
  const {workspace,source}=owned,{bindings,providers,ownership,control}=scope,signal=control.signal;
  const checkpoint=()=>checkResourceLeaseControl(control);
  const oldLinks=await readBimSourceDependencyLinksV1(source.root,checkpoint);
  const unique=new Map<string,number>(),selected=await selectMaterializationSourcesV1(bindings,workspace,source.root,providers,checkpoint);
  const measured=await inspectMaterializationSourcesV1(selected,checkpoint,unique);
  assert.ok(measured.length,"The exact BIM candidate has no ready provider generations");
  const summarize=(rows:typeof measured)=>rows.map(({root,generation,digest,entries,bytes,files})=>({root,generation,digest,entries,bytes,files}));
  const inventory=summarize(measured);
  const additionalBytes=inventory.reduce((total,row)=>total+row.bytes,0),additionalFiles=inventory.reduce((total,row)=>total+row.entries,0);
  return withShortLandSourceOverlayV1(workspace,source.root,{bytes:0,files:0,additionalBytes,additionalFiles,
    additionalUniqueSizes:[...unique.values()],additionalSourceRoots:inventory.map(row=>row.root)},control,async (allocated,placement)=>{
    const output=join(dirname(allocated),"d");
    let bound:Readonly<{lane:string;projection:readonly CheckoutSnapshotBindingV1[]}>|undefined;
    let materialized:Awaited<ReturnType<typeof materializeDependencySourcesV1>>|undefined;
    const verify=async()=>{
      checkpoint();
      assert.ok(materialized,"The BIM build lane has no materialized provider receipt");
      await ownership.recheck();
      await verifyMaterializationReceiptV1({version:1,generations:materialized.generations},output,checkpoint);
    };
    return body({
      async link(owner,lane) {
        assert.equal(owner,workspace,"Build link operation belongs to a different candidate workspace");
        if(bound)assert.equal(lane,bound.lane,"Build preparation selected a different dependency lane");
        if(materialized===undefined){
          const current=await inspectMaterializationSourcesV1(selected,checkpoint);
          assert.deepEqual(summarize(current),inventory,"Measured provider generations changed before materialization");
          materialized=await materializeDependencySourcesV1(current,workspace,lane,output,checkpoint,placement.mode);
        }
        await verify();
        requireBoundedWorkspaceBindingPathsV1(workspace,lane,signal);
        const projection=await bindBimBuildLaneV1({workspace,lane,bindings,oldLinks,signal,relocations:materialized.relocations,
          firstParty:rows=>deriveBimFirstPartyLinksV1(workspace,ownership,rows,signal)});
        requirePinnedWorkspaceBindingsV1(workspace,lane,output);
        if(bound)assert.deepEqual(projection,bound.projection,"Native refresh changed the exact dependency projection");
        bound={lane,projection};
      },
      async bindings(lane,stageSignal) {
        stageSignal?.throwIfAborted();
        assert.ok(bound?.lane===lane,"The native build did not acquire the bound dependency lane");
        await verify();
        stageSignal?.throwIfAborted();
        return bound.projection;
      },
    });
  });
}
