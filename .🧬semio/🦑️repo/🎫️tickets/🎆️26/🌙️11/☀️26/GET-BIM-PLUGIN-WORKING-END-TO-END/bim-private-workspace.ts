import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { lstat,mkdir,mkdtemp,readFile,realpath,rm } from "node:fs/promises";
import { dirname,isAbsolute,join,relative,resolve,sep } from "node:path";
import { observeCheckoutSourceDigestV1,readCheckoutSnapshotTableV1,retireCheckoutSnapshotV1,verifyCheckoutProjectionV1,verifyCheckoutSnapshotV1,withCheckoutSnapshotV1,withExistingCheckoutSnapshotV1,type CheckoutSnapshotV1,type CheckoutSnapshotBindingV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import { checkoutShortParentV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🏠️short-base/🟦️.ts";
import { landCloneTreeV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🪟️overlay/🟦️.ts";

type CandidateSource=Readonly<{origin:string;root:string;digest:string;signal:AbortSignal}>;
export type BimPrivateWorkspaceV1=Readonly<{workspace:string;state:string;source:CheckoutSnapshotV1;entries:readonly string[]}>;

/** 🧱 Holds a sealed candidate while its independent writable workspace and reattested source are in use. */
export async function withBimPrivateWorkspaceV1<T>(candidate:CandidateSource,body:(owned:BimPrivateWorkspaceV1)=>Promise<T>,publication?:Readonly<{commit:(value:T)=>Promise<void>;rollback:()=>Promise<void>}>):Promise<T>{
  const {origin,root,digest,signal}=candidate;
  let owner:string|undefined,workspace:string|undefined,sourceId:string|undefined,identity:Readonly<{dev:bigint;ino:bigint}>|undefined,retained=false,committing=false;
  const requireOwner=async()=>{
    assert.ok(owner&&identity,"Private BIM workspace owner required");
    const current=await lstat(owner,{bigint:true});
    assert.ok(current.isDirectory()&&current.dev===identity.dev&&current.ino===identity.ino,"The private BIM workspace owner changed");
  };
  try {
  const value=await withExistingCheckoutSnapshotV1(origin,root,signal,async held=>{
    assert.equal(held.digest,digest,"The candidate digest differs from its managed checkout");
    const table=await readCheckoutSnapshotTableV1(held.root);
    const parent=checkoutShortParentV1(origin);
    await mkdir(parent,{recursive:true});
    owner=await realpath(await mkdtemp(join(parent,"w-")));
    identity=await lstat(owner,{bigint:true});
    const workspaceRoot=join(owner,"r"),state=join(workspaceRoot,".cache");
    workspace=workspaceRoot;
    {
      const tops=new Set<string>();
      for(let index=0;index<table.length;index++){
        signal.throwIfAborted();
        const path=table.pathAt(index);
        assert.ok(join(workspaceRoot,path).length<=255,"The private BIM workspace path is too long");
        tops.add(path.split("/")[0]!);
      }
      const entries=[...tops];
      assert.ok(entries.length>0,"The candidate checkout has no selected source");
      await mkdir(workspaceRoot,{mode:0o700});
      await mkdir(state,{mode:0o700});
      for(const path of entries){
        signal.throwIfAborted();
        await requireOwner();
        await landCloneTreeV1(join(held.root,path),join(workspaceRoot,path),signal);
      }
      return await withCheckoutSnapshotV1({workspace:workspaceRoot,entries,expectedDigest:digest,omitGeneratedOutputs:true,settle:false,signal,readOnly:true},async source=>{
        sourceId=source.id;
        const verify=async()=>{
          await requireOwner();
          const result=await verifyCheckoutSnapshotV1(source.root,{signal,strictLinks:true,immutableFiles:true});
          assert.ok(result.ok&&result.digest===digest&&!result.extra.length,"The private BIM source changed or differs from the candidate");
        };
        await verify();
        const value=await body({workspace:workspaceRoot,state,source,entries});
        await verify();
        return value;
      });
    }
  });
  signal.throwIfAborted();
  if(publication){
    committing=true;
    await publication.commit(value);
    signal.throwIfAborted();
    retained=true;
  }
  return value;
  } catch(error) {
    if(committing&&publication)try{await publication.rollback();}catch(rollback){throw new AggregateError([error,rollback],"Private BIM publication rollback failed");}
    throw error;
  } finally {
    if(!retained&&owner){
      try {if(sourceId&&workspace)await retireCheckoutSnapshotV1({workspace,id:sourceId});}
      finally {await requireOwner();await rm(owner,{recursive:true,force:true});}
    }
  }
}

type BuildLane=Readonly<{liveRoot:string;snapshotRoot:string;mode:"root"|"digest";consistent:boolean}>;

/** 🔍 Compares the actual leased build lane with the private workspace's authenticated source. */
export async function bimBuildSourceVerifierV1(owned:BimPrivateWorkspaceV1,outputs:readonly string[],
  bindings?: (lane:BuildLane,signal?:AbortSignal)=>Promise<readonly CheckoutSnapshotBindingV1[]>) {
  const {entries,source,workspace}=owned;
  const table=await readCheckoutSnapshotTableV1(source.root);
  const declared=new Set(outputs);
  for(let index=0;index<table.length;index++){
    assert.ok(!declared.has(table.pathAt(index)),"A declared BIM build output overlaps an authenticated source");
  }
  return async (lane:BuildLane,phase:"before"|"after",signal?:AbortSignal)=>{
    assert.ok(lane.mode==="root"&&lane.consistent&&lane.liveRoot===workspace&&lane.snapshotRoot!==workspace,
      "The BIM release command did not acquire an exact private source lane");
    const outputFiles=phase==="after"?outputs:[];
    if(bindings){
      const projection=await bindings(lane,signal);
      assert.ok(projection.length&&projection.every(entry=>entry.path.split("/").includes("node_modules")),"Expected exact build-lane dependency bindings");
      const checked=await verifyCheckoutProjectionV1(source.root,lane.snapshotRoot,{bindingProjection:projection,outputFiles,signal});
      assert.ok(checked.ok&&checked.digest===source.digest&&!checked.extra.length,"The projected BIM build source differs from the authenticated candidate");
      return;
    }
    const observed=await observeCheckoutSourceDigestV1({workspace:lane.snapshotRoot,entries,omitGeneratedOutputs:true,settle:false,churn:"stable",signal},outputFiles);
    assert.equal(observed,source.digest,"The BIM release source lane differs from the authenticated candidate");
  };
}

/** 🔎 Checks a dependency-only projection against the candidate receipt, without granting runtime authority. */
export async function verifyBimCandidateProjectionV1(root:string,digest:string,projection:readonly CheckoutSnapshotBindingV1[],signal?:AbortSignal):Promise<void>{
  assert.match(digest,/^[a-f0-9]{64}$/u,"Exact candidate digest required");
  assert.ok(projection.every(entry=>entry.path.split("/").includes("node_modules")),"Projection must only contain dependency paths");
  const checked=await verifyCheckoutSnapshotV1(root,{signal,strictLinks:true,immutableFiles:true,bindingProjection:projection});
  assert.ok(checked.ok&&checked.digest===digest&&!checked.extra.length,"Candidate source or dependency projection differs from its receipt");
}

type BimRuntimeBindingsV1=Readonly<{workspace:string;signal:AbortSignal;bindings:ReadonlyMap<string,string>;planned:ReadonlyMap<string,string>;generations:ReadonlyMap<string,Readonly<{generation:string;verify:()=>Promise<Readonly<{sha256:string}>>}>>}>;
type BimRuntimeBindingScopeV1=<T>(body:(issued:BimRuntimeBindingsV1)=>Promise<T>)=>Promise<T>;

/** 🧷 Checks candidate-bound provider claims and direct projected links inside their issuer's lifetime. */
export async function withBimRuntimeBindingChecksV1<T>(request:Readonly<{workspace:string;root:string;digest:string;projection:readonly CheckoutSnapshotBindingV1[];firstParty:ReadonlyMap<string,string>}>,scope:BimRuntimeBindingScopeV1,body:()=>Promise<T>):Promise<T>{
  const inside=(root:string,path:string)=>{const part=relative(root,path);return part!==".."&&!part.startsWith(".."+sep)&&!isAbsolute(part);};
  return scope(async issued=>{
    const workspace=await realpath(request.workspace),root=await realpath(request.root);
    assert.equal(await realpath(issued.workspace),workspace,"Runtime binding owner differs from candidate workspace");
    assert.ok(request.projection.length,"Nonempty dependency projection required");
    const roots=new Map<string,Readonly<{generation:string;verify:()=>Promise<Readonly<{sha256:string}>>}>>(),seen=new Set<string>(),bindings=new Map<string,Readonly<{target:string;planned:string}>>(),targets=new Map<string,string>(),inventories=new Map<string,string>();
    for(const entry of request.projection){
      const parts=entry.path.split("/"),index=parts.indexOf("node_modules");
      assert.ok(index>=0&&!entry.path.includes("\\")&&!entry.path.includes("\0")&&!parts.some(part=>!part||part==="."||part===".."),"Dependency projection required");
      const source=join(workspace,...parts.slice(0,index+1)),target=issued.bindings.get(source),planned=issued.planned.get(source);
      assert.ok(target&&planned&&/^[a-f0-9]{64}$/u.test(planned),"Planned candidate binding required");
      const providers=[...issued.generations].filter(([provider,generation])=>inside(provider,target)&&generation.generation===planned);
      assert.equal(providers.length,1,"Exact planned generation provider required");
      const [provider,generation]=providers[0]!;roots.set(provider,generation);bindings.set(source,{target,planned});
      if(entry.kind!=="link")continue;
      const actual=await realpath(resolve(dirname(join(root,entry.path)),entry.target)),expected=request.firstParty.get(entry.path);
      targets.set(entry.path,actual);
      if(expected!==undefined){
        assert.ok(expected&&!isAbsolute(expected)&&!expected.split("/").some(part=>!part||part==="."||part===".."),"Exact first-party path required");
        const candidate=await realpath(join(root,expected));
        assert.ok(inside(root,candidate)&&actual===candidate,"First-party binding differs from candidate source");seen.add(entry.path);
      }else assert.ok(inside(await realpath(provider),actual),"Dependency link escapes its issued provider");
    }
    assert.equal(seen.size,request.firstParty.size,"Missing first-party binding");
    const verify=async()=>{
      issued.signal.throwIfAborted();
      for(const [source,held] of bindings)assert.ok(issued.bindings.get(source)===held.target&&issued.planned.get(source)===held.planned,"Candidate runtime binding changed");
      for(const [provider,generation] of roots){const result=await generation.verify();assert.match(result.sha256,/^[a-f0-9]{64}$/u,"Verified provider inventory required");const before=inventories.get(provider);if(before!==undefined)assert.equal(result.sha256,before,"Provider inventory changed");else inventories.set(provider,result.sha256);}
      for(const entry of request.projection)if(entry.kind==="link")assert.equal(await realpath(resolve(dirname(join(root,entry.path)),entry.target)),targets.get(entry.path),"Dependency target changed");
      await verifyBimCandidateProjectionV1(root,request.digest,request.projection,issued.signal);
    };
    await verify();const value=await body();await verify();return value;
  });
}

type BimPlannedReportV1=Readonly<{version:1;sha256:string;scopes:readonly Readonly<{scope:string;generation:string|null;receiptFingerprint:string|null;bindings:readonly Readonly<{sourceDirectory:string;targetDirectory:string}>[]}>[]}>;

/** 🧬 Correlates native planned-input rows with the independently captured provider bindings. */
export function extractBimPlannedBindingsV1(workspace:string,current:BimPlannedReportV1,captured:ReadonlyMap<string,string>,generations:ReadonlyMap<string,Readonly<{generation:string}>>):ReadonlyMap<string,string>{
  const root=resolve(workspace),inside=(base:string,path:string)=>{const part=relative(base,path);return part!==".."&&!part.startsWith(".."+sep)&&!isAbsolute(part);};
  assert.ok(current.version===1&&/^[a-f0-9]{64}$/u.test(current.sha256)&&current.scopes.length,"Exact current planned report required");
  const planned=new Map<string,string>(),scopes=new Set<string>();
  for(const scope of current.scopes){
    assert.ok(!scopes.has(scope.scope)&&scope.generation&&/^[a-f0-9]{64}$/u.test(scope.generation)&&scope.receiptFingerprint&&scope.bindings.length,"Complete planned owner receipt required");scopes.add(scope.scope);
    for(const binding of scope.bindings){
      const source=binding.sourceDirectory,target=binding.targetDirectory;
      assert.ok(isAbsolute(source)&&resolve(source)===source&&inside(root,source)&&source.split(sep).at(-1)==="node_modules"&&isAbsolute(target)&&resolve(target)===target&&!planned.has(source),"Exact unique candidate binding required");
      assert.equal(captured.get(source),target,"Planned source binding differs from issued capture");
      const matching=[...generations].filter(([provider,value])=>inside(provider,target)&&value.generation===scope.generation);
      assert.equal(matching.length,1,"Planned generation differs from issued capture");
      planned.set(source,scope.generation);
    }
  }
  assert.equal(planned.size,captured.size,"Unplanned captured bindings refused");
  return planned;
}

type BimOwnershipCustodyV1=Readonly<{scopes:readonly Readonly<{manifest:string;packages:readonly string[]}>[];observed:()=>Readonly<{root:string;texts:readonly Readonly<{path:string;sha256:string}>[]}>;recheck:()=>Promise<void>}>;

/** 🪪 Derives direct workspace package bindings from native ownership and attested manifest text. */
export async function deriveBimFirstPartyLinksV1(workspace:string,custody:BimOwnershipCustodyV1,projection:readonly CheckoutSnapshotBindingV1[],signal?:AbortSignal):Promise<ReadonlyMap<string,string>>{
  const root=await realpath(workspace),observed=custody.observed();
  assert.equal(await realpath(observed.root),root,"Exact candidate ownership root required");
  const texts=new Map(observed.texts.map(row=>[row.path,row.sha256])),manifests=new Set<string>();
  for(const scope of custody.scopes){manifests.add(scope.manifest);for(const path of scope.packages)manifests.add(path+"/package.json");}
  const names=new Map<string,string>();await custody.recheck();
  for(const path of manifests){
    signal?.throwIfAborted();
    const parts=path.split("/");assert.ok(parts.at(-1)==="package.json"&&!path.includes("\\")&&!parts.some(part=>!part||part==="."||part===".."),"Exact owned manifest path required");
    const expected=texts.get(path);assert.ok(expected&&/^[a-f0-9]{64}$/u.test(expected),"Observed owner manifest required");
    const file=join(root,...parts),facts=await lstat(file);assert.ok(facts.isFile()&&!facts.isSymbolicLink()&&facts.size<=8388608,"Physical bounded owner manifest required");
    const bytes=await readFile(file,{signal});assert.equal(createHash("sha256").update(bytes).digest("hex"),expected,"Owner manifest differs from custody");
    const {name}=JSON.parse(bytes.toString("utf8"));if(name===undefined)continue;
    assert.ok(typeof name==="string"&&/^(?:@[a-zA-Z0-9._~-]+\/)?[a-zA-Z0-9._~-]+$/u.test(name)&&!name.split("/").some((part:string)=>part==="."||part===".."||part==="node_modules"),"Canonical workspace package name required");
    const directory=parts.slice(0,-1).join("/");if(!directory)continue;
    assert.ok(!names.has(name),"Ambiguous workspace package name");names.set(name,directory);
  }
  const links=new Map<string,string>();
  for(const entry of projection)if(entry.kind==="link"){const parts=entry.path.split("/"),index=parts.indexOf("node_modules"),name=parts.slice(index+1).join("/");if(index>=0&&names.has(name))links.set(entry.path,names.get(name)!);}
  await custody.recheck();return links;
}
