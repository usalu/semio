import assert from "node:assert/strict";
import { lstat,mkdir,mkdtemp,realpath,rm } from "node:fs/promises";
import { join } from "node:path";
import { observeCheckoutSourceDigestV1,readCheckoutSnapshotTableV1,retireCheckoutSnapshotV1,verifyCheckoutSnapshotV1,withCheckoutSnapshotV1,withExistingCheckoutSnapshotV1,type CheckoutSnapshotV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import { checkoutShortParentV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🏠️short-base/🟦️.ts";
import { landCloneTreeV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🪟️overlay/🟦️.ts";

type CandidateSource=Readonly<{origin:string;root:string;digest:string;signal:AbortSignal}>;
type PrivateWorkspace=Readonly<{workspace:string;state:string;source:CheckoutSnapshotV1;entries:readonly string[];retain:()=>void}>;

/** 🧱 Holds a sealed candidate while its independent writable workspace and reattested source are in use. */
export function withBimPrivateWorkspaceV1<T>(candidate:CandidateSource,body:(owned:PrivateWorkspace)=>Promise<T>):Promise<T>{
  const {origin,root,digest,signal}=candidate;
  return withExistingCheckoutSnapshotV1(origin,root,signal,async held=>{
    assert.equal(held.digest,digest,"The candidate digest differs from its managed checkout");
    const table=await readCheckoutSnapshotTableV1(held.root);
    const parent=checkoutShortParentV1(origin);
    await mkdir(parent,{recursive:true});
    const owner=await realpath(await mkdtemp(join(parent,"w-")));
    const identity=await lstat(owner,{bigint:true});
    const workspace=join(owner,"r"),state=join(workspace,".cache");
    let sourceId:string|undefined,retained=false;
    const requireOwner=async()=>{
      const current=await lstat(owner,{bigint:true});
      assert.ok(current.isDirectory()&&current.dev===identity.dev&&current.ino===identity.ino,"The private BIM workspace owner changed");
    };
    try {
      const tops=new Set<string>();
      for(let index=0;index<table.length;index++){
        signal.throwIfAborted();
        const path=table.pathAt(index);
        assert.ok(join(workspace,path).length<=255,"The private BIM workspace path is too long");
        tops.add(path.split("/")[0]!);
      }
      const entries=[...tops];
      assert.ok(entries.length>0,"The candidate checkout has no selected source");
      await mkdir(workspace,{mode:0o700});
      await mkdir(state,{mode:0o700});
      for(const path of entries){
        signal.throwIfAborted();
        await requireOwner();
        await landCloneTreeV1(join(held.root,path),join(workspace,path),signal);
      }
      return await withCheckoutSnapshotV1({workspace,entries,expectedDigest:digest,omitGeneratedOutputs:true,settle:false,signal,readOnly:true},async source=>{
        sourceId=source.id;
        const verify=async()=>{
          await requireOwner();
          const result=await verifyCheckoutSnapshotV1(source.root,{signal,strictLinks:true,immutableFiles:true});
          assert.ok(result.ok&&result.digest===digest&&!result.extra.length,"The private BIM source changed or differs from the candidate");
        };
        await verify();
        const value=await body({workspace,state,source,entries,retain:()=>{retained=true;}});
        await verify();
        return value;
      });
    } finally {
      try {
        if(sourceId&&!retained)await retireCheckoutSnapshotV1({workspace,id:sourceId});
      } finally {
        if(!retained){
          await requireOwner();
          await rm(owner,{recursive:true,force:true});
        }
      }
    }
  });
}

type BuildLane=Readonly<{liveRoot:string;snapshotRoot:string;mode:"root"|"digest";consistent:boolean}>;

/** 🔍 Compares the actual leased build lane with the private workspace's authenticated source. */
export async function bimBuildSourceVerifierV1(owned:PrivateWorkspace,outputs:readonly string[]) {
  const {entries,source,workspace}=owned;
  const table=await readCheckoutSnapshotTableV1(source.root);
  const declared=new Set(outputs);
  for(let index=0;index<table.length;index++){
    assert.ok(!declared.has(table.pathAt(index)),"A declared BIM build output overlaps an authenticated source");
  }
  return async (lane:BuildLane,phase:"before"|"after",signal?:AbortSignal)=>{
    assert.ok(lane.mode==="root"&&lane.consistent&&lane.liveRoot===workspace&&lane.snapshotRoot!==workspace,
      "The BIM release command did not acquire an exact private source lane");
    const observed=await observeCheckoutSourceDigestV1({workspace:lane.snapshotRoot,entries,omitGeneratedOutputs:true,settle:false,churn:"stable",signal},
      phase==="after"?outputs:[]);
    assert.equal(observed,source.digest,"The BIM release source lane differs from the authenticated candidate");
  };
}
