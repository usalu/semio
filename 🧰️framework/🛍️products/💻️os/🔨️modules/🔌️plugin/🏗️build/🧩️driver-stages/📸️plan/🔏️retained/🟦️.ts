import {withRepositoryCargoPreparationV1,repositoryCargoPreparationStorageV1} from "../../../../../../../🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🛠️preparation/🟦️.ts";
import {withPreparedNativeCargoBatchV1} from "../../../../../../../🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/🟦️.ts";
import {createHash} from "node:crypto";
import {readFileSync,realpathSync} from "node:fs";
import {basename,isAbsolute,join,relative,resolve,sep} from "node:path";
import {validateJsonSchemaSubset} from "../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {requireIssuedResourceControlInvocationV1,requireIssuedResourceControlRefinementV1,scriptInvocationEnvironment,type ScriptInvocation} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {checkResourceLeaseControl,type ResourceLeaseControl} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {checkoutSnapshotBaseV1,checkoutSnapshotIdV1,checkoutSnapshotProtocolV1,readCheckoutSnapshotRowsV1,withExistingCheckoutSnapshotV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import {readNativeCallerAuthorityV1,sameCallerCheckoutV1} from "../../../../../../../🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/📦️artifacts/🟦️.ts";
import {requireHeldCargoPreparationV1,requirePendingCargoPreparationBatchV1,requireCompletedCargoPreparationBatchV1,type HeldCargoPreparationV1,type CargoPreparationBatchV1} from "../../../../../../../🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🛠️preparation/🟦️.ts";
import {cargoPreparationInputV1} from "../../../../../../../🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🛠️preparation/🧾️custody/🟦️.ts";
import {assertCargoPreparationCutInputsV1,assertCargoPreparationCutObservationsV1} from "../../../../../../../🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🛠️preparation/🧾️custody/📸️cut/🟦️.ts";
import {bindRetainedPlaygroundPreparationSelectionV1,requireRetainedPlaygroundPreparationOverlayV1,withRetainedSourceCutPreparationOverlayV1,type PlaygroundSourceCutV1,type PlaygroundSourceOverlayV1} from "../../../../../../../🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/📸️cut/🟦️.ts";
import {componentSnapshotPlanV1,componentSnapshotFactoryReleasePlanV1,componentSnapshotFactoryRostersV1,type ComponentFactoryRosterV1} from "../🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

declare const claimBrand:unique symbol,pendingBrand:unique symbol,factoryClaimBrand:unique symbol,factoryPendingBrand:unique symbol;
export type RetainedComponentClaimV1=Readonly<{readonly [claimBrand]:true}>;
export type PendingRetainedComponentClaimV1=Readonly<{readonly [pendingBrand]:true}>;
export type RetainedComponentFactoryClaimV1=Readonly<{readonly [factoryClaimBrand]:true}>;
export type PendingRetainedComponentFactoryClaimV1=Readonly<{readonly [factoryPendingBrand]:true}>;
type Source=Readonly<{sourceRoot:string;sourceDigest:string}>;
type Row=ReturnType<typeof requireHeldCargoPreparationV1>;
type Retained=Readonly<{cut:PlaygroundSourceCutV1;overlay:PlaygroundSourceOverlayV1}>;
type Scope={kind?:"factory";retained:Retained;invocation:ScriptInvocation;control:ResourceLeaseControl;workspace:string;source:Source;rows:readonly Row[];expected:readonly string[];declarations:readonly string[];plugins:readonly string[];batch:CargoPreparationBatchV1;active:boolean;borrowing:boolean;manifestEvidence?:readonly Readonly<{path:string;sha256:string}>[];rosters?:readonly ComponentFactoryRosterV1[]};
const pending=new WeakMap<object,Scope>(),claims=new WeakMap<object,Scope>();
const key=(manifest:string,packages:readonly string[])=>JSON.stringify([manifest,[...packages].sort()]);

function checkSource(source:Source,workspace:string):void{
 if(validateJsonSchemaSubset(schema,source).length||!isAbsolute(source.sourceRoot)||resolve(source.sourceRoot)!==source.sourceRoot)throw Error("Canonical retained component source required");
 const root=source.sourceRoot,id=checkoutSnapshotIdV1(source.sourceDigest),base=checkoutSnapshotBaseV1(workspace);if(root!==join(base,id)||realpathSync(root)!==join(realpathSync(base),id))throw Error("Held managed component snapshot required");
 const protocol=checkoutSnapshotProtocolV1(),receipt=JSON.parse(readFileSync(join(root,protocol.receiptName),"utf8")) as {origin?:string;digest?:string},digest=createHash("sha256").update(readFileSync(join(root,protocol.rowsName))).digest("hex");
 if(receipt.origin!==workspace||receipt.digest!==source.sourceDigest||digest!==source.sourceDigest||basename(root)!==id)throw Error("Exact retained component source receipt required");
}
function check(scope:Scope,invocation:ScriptInvocation,control:ResourceLeaseControl):Source{
 if(scope.invocation!==invocation)throw Error("Exact retained component Original required");requireIssuedResourceControlInvocationV1(control,invocation);requireIssuedResourceControlRefinementV1(scope.control,control);checkResourceLeaseControl(control);checkSource(scope.source,scope.workspace);
 const inputRoot=requireRetainedPlaygroundPreparationOverlayV1(invocation,scope.retained.cut,scope.retained.overlay,control).overlayRoot;
 if(scope.rows.some(row=>row.root!==inputRoot||row.retainedSourceRoot!==scope.source.sourceRoot)||JSON.stringify(scope.rows.map(row=>key(row.manifest,row.packages)).sort())!==JSON.stringify(scope.expected))throw Error("Exact retained component preparation set required");
 for(const row of scope.rows){const local=relative(inputRoot,row.lock.path);if(isAbsolute(local)||local===".."||local.startsWith(".."+sep)||!row.lock.sha256||cargoPreparationInputV1(scope.source.sourceRoot,join(scope.source.sourceRoot,local),"file").sha256!==row.lock.sha256)throw Error("Retained component lock differs from held preparation");assertCargoPreparationCutInputsV1(inputRoot,scope.source.sourceRoot,row.inputs);assertCargoPreparationCutObservationsV1(inputRoot,scope.source.sourceRoot,row.observations);}
 if(scope.kind==="factory"){const plan=componentSnapshotFactoryReleasePlanV1(scope.workspace,scope.source.sourceRoot,new Set(scope.plugins));requireRetainedFactoryBatchV1(scope.workspace,plan,scope.rows);const declarations=plan.passes.flatMap(pass=>pass.packages.map(row=>JSON.stringify([row.manifest,row.name])));if(JSON.stringify(declarations.sort())!==JSON.stringify([...scope.declarations].sort()))throw Error("Exact retained factory declarations required");for(const item of scope.manifestEvidence??[])if(cargoPreparationInputV1(scope.source.sourceRoot,join(scope.source.sourceRoot,item.path),"file").sha256!==item.sha256)throw Error("Retained factory manifest differs from source receipt");}
 return scope.source;
}
/** 🪪️ Requires the live retained source and exact completed preparation scope. */
export function requireRetainedComponentClaimV1(value:unknown,invocation:ScriptInvocation,control:ResourceLeaseControl):Source{if(!value||typeof value!=="object")throw Error("Live retained component claim required");const scope=claims.get(value);if(!scope?.active||scope.kind==="factory")throw Error("Live retained component claim required");return check(scope,invocation,control);}
/** 🎯️ Requires an actual declared component package of this claim. */
export function requireRetainedComponentClaimDeclarationV1(value:unknown,invocation:ScriptInvocation,control:ResourceLeaseControl,manifest:string,packageName:string):void{requireRetainedComponentClaimV1(value,invocation,control);if(!claims.get(value as object)!.declarations.includes(JSON.stringify([manifest,packageName])))throw Error("Exact retained component declaration required");}
/** 🗺️ Projects only a nonempty selected subset of the retained source plan. */
export function requireRetainedComponentClaimPlanV1(value:unknown,invocation:ScriptInvocation,control:ResourceLeaseControl,pluginIds:ReadonlySet<string>){const source=requireRetainedComponentClaimV1(value,invocation,control),scope=claims.get(value as object)!;if(!pluginIds.size||[...pluginIds].some(id=>!scope.plugins.includes(id)))throw Error("Selected retained components required");const plan=componentSnapshotPlanV1(scope.workspace,source.sourceRoot,pluginIds,"release");if(!plan.passes.length)throw Error("Nonempty retained component plan required");for(const pass of plan.passes)for(const row of pass.packages)if(!scope.declarations.includes(JSON.stringify([row.manifest,row.name])))throw Error("Exact retained component declaration required");return plan;}
/** ⏳️ Records a non-authorizing claim under the exact still-held Cargo batch. */
export async function prepareRetainedComponentClaimV1(invocation:ScriptInvocation,source:Source,control:ResourceLeaseControl,held:readonly HeldCargoPreparationV1[],batch:CargoPreparationBatchV1,pluginIds:ReadonlySet<string>,retained:Retained):Promise<PendingRetainedComponentClaimV1>{
 requireIssuedResourceControlInvocationV1(control,invocation);const members=Object.freeze([...held]);requirePendingCargoPreparationBatchV1(batch,members,control);const authority=readNativeCallerAuthorityV1(invocation.capabilities),workspace=authority.repositoryRoot;if(authority.original.buildMode!=="release"||!sameCallerCheckoutV1(authority.original,workspace)||!pluginIds.size||retained?.cut.sourceRoot!==source.sourceRoot||retained.cut.sourceDigest!==source.sourceDigest)throw Error("Actual selected release component caller required");checkSource(source,workspace);const captured=Object.freeze({...source}),selected=Object.freeze([...pluginIds].sort());
 requirePendingCargoPreparationBatchV1(batch,members,control);checkSource(captured,workspace);
 const plan=componentSnapshotPlanV1(workspace,captured.sourceRoot,new Set(selected),"release"),expected=plan.passes.map(pass=>key(relative(workspace,pass.manifest).split(sep).join("/"),pass.packages.map(row=>row.name))).sort(),declarations=plan.passes.flatMap(pass=>pass.packages.map(row=>JSON.stringify([row.manifest,row.name]))),scope:Scope={retained:Object.freeze({...retained}),invocation,control,workspace,source:captured,rows:Object.freeze(members.map(item=>requireHeldCargoPreparationV1(item,control))),expected:Object.freeze(expected),declarations:Object.freeze(declarations),plugins:selected,batch,active:false,borrowing:false};if(!expected.length)throw Error("Nonempty retained component plan required");check(scope,invocation,control);const token=Object.freeze({}) as PendingRetainedComponentClaimV1;pending.set(token,scope);return token;
}
/** 🔐️ Seals only after the actual preparation batch has released its lease. */
export function sealRetainedComponentClaimV1(value:unknown,invocation:ScriptInvocation,control:ResourceLeaseControl,retainedControl:ResourceLeaseControl):RetainedComponentClaimV1{if(!value||typeof value!=="object")throw Error("Pending retained component claim required");const scope=pending.get(value);if(!scope||scope.kind==="factory")throw Error("Pending retained component claim required");requireCompletedCargoPreparationBatchV1(scope.batch,control);requireIssuedResourceControlInvocationV1(retainedControl,invocation);requireIssuedResourceControlRefinementV1(retainedControl,control);check(scope,invocation,control);pending.delete(value);const token=Object.freeze({}) as RetainedComponentClaimV1;claims.set(token,{...scope,control:retainedControl});return token;}
/** 🧵️ Borrows a sealed claim and retires it after its consumer settles. */
export async function withRetainedComponentClaimV1<T>(value:RetainedComponentClaimV1,invocation:ScriptInvocation,control:ResourceLeaseControl,body:(claim:RetainedComponentClaimV1)=>Promise<T>):Promise<T>{const scope=claims.get(value);if(!scope||scope.kind==="factory"||scope.borrowing||typeof body!=="function")throw Error("Sealed retained component claim required");if(scope.invocation!==invocation)throw Error("Exact retained component Original required");requireIssuedResourceControlInvocationV1(control,invocation);requireIssuedResourceControlRefinementV1(scope.control,control);scope.borrowing=true;try{return await withExistingCheckoutSnapshotV1(scope.workspace,scope.source.sourceRoot,control.signal,async snapshot=>{if(snapshot.digest!==scope.source.sourceDigest)throw Error("Exact retained component source receipt required");scope.active=true;try{check(scope,invocation,control);const result=await body(value);check(scope,invocation,control);return result;}finally{scope.active=false;}});}finally{scope.borrowing=false;claims.delete(value);}}

export function withPreparedRetainedComponentClaimV1<T>(workspace:string,invocation:ScriptInvocation,source:Source,pluginIds:ReadonlySet<string>,body:(claim:RetainedComponentClaimV1,control:ResourceLeaseControl)=>Promise<T>):Promise<T>{
 const selected=new Set(pluginIds),current=Object.freeze({...source}),authority=readNativeCallerAuthorityV1(invocation.capabilities);
 if(authority.original.buildMode!=="release"||!selected.size||typeof body!=="function")throw Error("Actual selected release components required");
 const rows=componentSnapshotPlanV1(workspace,current.sourceRoot,selected,"release").passes.map(pass=>({manifest:relative(workspace,pass.manifest).split(sep).join("/"),packages:pass.packages.map(row=>row.name)}));
 return withRetainedSourceCutPreparationOverlayV1(workspace,invocation,[],current.sourceDigest,async(cut,overlay,control)=>{
  const sealed=await withRepositoryCargoPreparationV1(workspace,overlay.root,invocation,control,scriptInvocationEnvironment(invocation,process.env),async(_environment,phase)=>{
   const pending=await withPreparedNativeCargoBatchV1(workspace,rows,invocation,repositoryCargoPreparationStorageV1(workspace,authority.codeRoot),phase,(held,batch)=>Promise.resolve(prepareRetainedComponentClaimV1(invocation,current,phase.leaseControl,held,batch,selected,{cut,overlay})),{cut,overlay});
   return sealRetainedComponentClaimV1(pending,invocation,phase.leaseControl,control);
  });
  return withRetainedComponentClaimV1(sealed,invocation,control,claim=>body(claim,control));
 });
}

/** 🧮️ Requires the exact release factory Cargo preparation set. */
export function requireRetainedFactoryBatchV1(workspace:string,plan:ReturnType<typeof componentSnapshotFactoryReleasePlanV1>,rows:readonly Pick<Row,"manifest"|"packages">[]):void{
 if(!plan.passes.length||plan.passes.some(pass=>pass.profile!=="release"||pass.target!=="wasm32-wasip2"||!pass.packages.length))throw Error("Nonempty release factory preparation required");
 const expected=plan.passes.map(pass=>JSON.stringify([relative(workspace,pass.manifest).split(sep).join("/"),[...pass.packages.map(row=>row.name)].sort()])).sort(),actual=rows.map(row=>JSON.stringify([row.manifest,[...row.packages].sort()])).sort();
 if(JSON.stringify(expected)!==JSON.stringify(actual))throw Error("Exact retained factory preparation set required");
}

/** 🪪️ Requires a live, scoped and rechecked factory claim. */
export function requireRetainedComponentFactoryClaimV1(value:unknown,invocation:ScriptInvocation,control:ResourceLeaseControl):Source{if(!value||typeof value!=="object")throw Error("Live retained factory claim required");const scope=claims.get(value);if(!scope?.active||scope.kind!=="factory")throw Error("Live retained factory claim required");return check(scope,invocation,control);}

/** 🎯️ Requires an actual factory shard declaration. */
export function requireRetainedComponentFactoryClaimDeclarationV1(value:unknown,invocation:ScriptInvocation,control:ResourceLeaseControl,manifest:string,packageName:string):void{requireRetainedComponentFactoryClaimV1(value,invocation,control);if(!claims.get(value as object)!.declarations.includes(JSON.stringify([manifest,packageName])))throw Error("Exact retained factory declaration required");}

/** 🗺️ Projects a selected subset from the live factory claim. */
export function requireRetainedComponentFactoryClaimPlanV1(value:unknown,invocation:ScriptInvocation,control:ResourceLeaseControl,pluginIds:ReadonlySet<string>){const source=requireRetainedComponentFactoryClaimV1(value,invocation,control),scope=claims.get(value as object)!;if(!pluginIds.size||[...pluginIds].some(id=>!scope.plugins.includes(id)))throw Error("Selected retained factories required");const plan=componentSnapshotFactoryReleasePlanV1(scope.workspace,source.sourceRoot,pluginIds);requireRetainedComponentFactoryClaimV1(value,invocation,control);return plan;}

/** 📋️ Returns only rosters captured by the live factory claim. */
export function requireRetainedComponentFactoryClaimRostersV1(value:unknown,invocation:ScriptInvocation,control:ResourceLeaseControl,pluginIds:ReadonlySet<string>):readonly ComponentFactoryRosterV1[]{requireRetainedComponentFactoryClaimPlanV1(value,invocation,control,pluginIds);const scope=claims.get(value as object)!,rosters=(scope.rosters??[]).filter(row=>pluginIds.has(row.plugin));if(rosters.length!==pluginIds.size)throw Error("Exact retained factory rosters required");return rosters;}

/** 🧾️ Compares both retained descriptor encodings byte for byte. */
export function requireMatchingRetainedFactoryDescriptorV1(actual:Readonly<{jsonBytes:Uint8Array;packBytes:Uint8Array}>,expected:Readonly<{jsonBytes:Uint8Array;packBytes:Uint8Array}>):void{for(const key of ["jsonBytes","packBytes"] as const){const a=actual[key],b=expected[key];if(!(a instanceof Uint8Array)||!(b instanceof Uint8Array)||a.length!==b.length||a.some((byte,index)=>byte!==b[index]))throw Error("Exact retained factory descriptor required");}}

/** ⏳️ Captures a factory claim only under its exact pending preparation batch. */
export async function prepareRetainedComponentFactoryClaimV1(invocation:ScriptInvocation,source:Source,control:ResourceLeaseControl,held:readonly HeldCargoPreparationV1[],batch:CargoPreparationBatchV1,pluginIds:ReadonlySet<string>,retained:Retained):Promise<PendingRetainedComponentFactoryClaimV1>{
 requireIssuedResourceControlInvocationV1(control,invocation);const members=Object.freeze([...held]);requirePendingCargoPreparationBatchV1(batch,members,control);const authority=readNativeCallerAuthorityV1(invocation.capabilities),workspace=authority.repositoryRoot;if(authority.original.buildMode!=="release"||!sameCallerCheckoutV1(authority.original,workspace)||!pluginIds.size||retained?.cut.sourceRoot!==source.sourceRoot||retained.cut.sourceDigest!==source.sourceDigest)throw Error("Actual selected release factory caller required");checkSource(source,workspace);
 const captured=Object.freeze({...source}),selected=Object.freeze([...pluginIds].sort()),plan=componentSnapshotFactoryReleasePlanV1(workspace,captured.sourceRoot,new Set(selected)),rosters=componentSnapshotFactoryRostersV1(captured.sourceRoot,new Set(selected)),rows=Object.freeze(members.map(item=>requireHeldCargoPreparationV1(item,control)));requireRetainedFactoryBatchV1(workspace,plan,rows);if(rosters.length!==selected.length)throw Error("Exact retained factory rosters required");
 const ledger=await readCheckoutSnapshotRowsV1(captured.sourceRoot),paths=[...new Set(rosters.flatMap(row=>[row.owner.manifest,...row.shards.map(shard=>shard.manifest)]))],manifestEvidence=Object.freeze(paths.map(path=>{if(isAbsolute(path)||path===".."||path.startsWith("../"))throw Error("Factory manifest inside retained source required");const sha256=ledger.get(path);if(!sha256||cargoPreparationInputV1(captured.sourceRoot,join(captured.sourceRoot,path),"file").sha256!==sha256)throw Error("Factory manifest differs from source receipt");return Object.freeze({path,sha256});}));
 requirePendingCargoPreparationBatchV1(batch,members,control);const scope:Scope={kind:"factory",retained:Object.freeze({...retained}),invocation,control,workspace,source:captured,rows,expected:Object.freeze(plan.passes.map(pass=>key(relative(workspace,pass.manifest).split(sep).join("/"),pass.packages.map(row=>row.name))).sort()),declarations:Object.freeze(plan.passes.flatMap(pass=>pass.packages.map(row=>JSON.stringify([row.manifest,row.name])))),plugins:selected,batch,active:false,borrowing:false,manifestEvidence,rosters:Object.freeze(rosters)};check(scope,invocation,control);const token=Object.freeze({}) as PendingRetainedComponentFactoryClaimV1;pending.set(token,scope);return token;
}

/** 🔐️ Seals a factory claim after its actual Cargo batch completes. */
export function sealRetainedComponentFactoryClaimV1(value:unknown,invocation:ScriptInvocation,control:ResourceLeaseControl,retainedControl:ResourceLeaseControl):RetainedComponentFactoryClaimV1{if(!value||typeof value!=="object")throw Error("Pending retained factory claim required");const scope=pending.get(value);if(!scope||scope.kind!=="factory")throw Error("Pending retained factory claim required");requireCompletedCargoPreparationBatchV1(scope.batch,control);requireIssuedResourceControlInvocationV1(retainedControl,invocation);requireIssuedResourceControlRefinementV1(retainedControl,control);check(scope,invocation,control);pending.delete(value);const token=Object.freeze({}) as RetainedComponentFactoryClaimV1;claims.set(token,{...scope,control:retainedControl});return token;}

/** 🧵️ Lends a factory claim while its exact source snapshot remains held. */
export async function withRetainedComponentFactoryClaimV1<T>(value:RetainedComponentFactoryClaimV1,invocation:ScriptInvocation,control:ResourceLeaseControl,body:(claim:RetainedComponentFactoryClaimV1)=>Promise<T>):Promise<T>{const scope=claims.get(value);if(!scope||scope.kind!=="factory"||scope.borrowing||typeof body!=="function")throw Error("Sealed retained factory claim required");if(scope.invocation!==invocation)throw Error("Exact retained factory Original required");requireIssuedResourceControlInvocationV1(control,invocation);requireIssuedResourceControlRefinementV1(scope.control,control);scope.borrowing=true;try{return await withExistingCheckoutSnapshotV1(scope.workspace,scope.source.sourceRoot,control.signal,async snapshot=>{if(snapshot.digest!==scope.source.sourceDigest)throw Error("Exact retained component source receipt required");scope.active=true;try{check(scope,invocation,control);const result=await body(value);check(scope,invocation,control);return result;}finally{scope.active=false;}});}finally{scope.borrowing=false;claims.delete(value);}}

/** 🚪️ Drives the factory release preparation and lends its sealed claim within the original overlay. */
export function withPreparedRetainedComponentFactoryClaimV1<T>(workspace:string,invocation:ScriptInvocation,source:Source,pluginIds:ReadonlySet<string>,body:(claim:RetainedComponentFactoryClaimV1,control:ResourceLeaseControl)=>Promise<T>):Promise<T>{
 const authority=readNativeCallerAuthorityV1(invocation.capabilities),selected=new Set([...pluginIds].sort()),current=Object.freeze({...source});
 if(authority.original.buildMode!=="release"||!sameCallerCheckoutV1(authority.original,workspace)||!selected.size||typeof body!=="function")throw Error("Actual selected release factories required");
 const plan=componentSnapshotFactoryReleasePlanV1(workspace,current.sourceRoot,selected);
 const rows=plan.passes.map(pass=>({manifest:relative(workspace,pass.manifest).split(sep).join("/"),packages:pass.packages.map(row=>row.name)}));
 requireRetainedFactoryBatchV1(workspace,plan,rows);
 return withRetainedSourceCutPreparationOverlayV1(workspace,invocation,[],current.sourceDigest,async(cut,overlay,control)=>{
  bindRetainedPlaygroundPreparationSelectionV1(invocation,cut,overlay,control,rows);
  const sealed=await withRepositoryCargoPreparationV1(workspace,overlay.root,invocation,control,scriptInvocationEnvironment(invocation,process.env),async(_environment,phase)=>{
   const pending=await withPreparedNativeCargoBatchV1(workspace,rows,invocation,repositoryCargoPreparationStorageV1(workspace,authority.codeRoot),phase,(held,batch)=>prepareRetainedComponentFactoryClaimV1(invocation,current,phase.leaseControl,held,batch,selected,{cut,overlay}),{cut,overlay});
   return sealRetainedComponentFactoryClaimV1(pending,invocation,phase.leaseControl,control);
  });
  return withRetainedComponentFactoryClaimV1(sealed,invocation,control,claim=>body(claim,control));
 });
}
