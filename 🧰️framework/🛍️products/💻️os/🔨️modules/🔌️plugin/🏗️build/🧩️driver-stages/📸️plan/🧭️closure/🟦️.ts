import {relative,sep} from "node:path";
import {componentPassPlanV1} from "../../../../../../../🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🟦️.ts";
import {buildModePolicy,type BuildMode} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🎚️mode/🟦️.ts";
import {componentsDescribeArgumentsV1} from "../../../../🖨️describe/🧩️component-stage/🟦️.ts";
import {DESCRIPTOR_EMITTER_MANIFEST_V1,descriptorEmitterPinArgumentsV1,type DescriptorEmitterPinV1} from "../../../../🖨️describe/🛠️emitter/📋️contract/🟦️.ts";
import {componentProfileV1,type ComponentProfileV1} from "../../../../🖨️describe/🏷️component-receipt/🟦️.ts";
import {requireRetainedComponentBuildV1} from "../🧭️authority/🟦️.ts";

type PlanShapeV1=Readonly<{passes:readonly Readonly<{manifest:string}>[];jobs?:readonly unknown[];stageAfter?:Readonly<Record<string,readonly unknown[]>>}>;
const independentV1=(plan:PlanShapeV1)=>(plan.jobs?.length??0)===0&&Object.values(plan.stageAfter??{}).every(rows=>rows.length===0);

export type ComponentSnapshotLockScopeV1=Readonly<{kind:"unscoped"}>|Readonly<{kind:"scoped";manifests:readonly string[]}>;
/** 🔒️ Limits snapshot lock reconciliation to the workspaces in the live and captured component plans; a plan is `undefined` when its source names none. */
export function componentSnapshotLockScopeV1(input:Readonly<{repoRoot:string;pluginIds:ReadonlySet<string>;livePlan:PlanShapeV1|undefined;stagedPlan:PlanShapeV1|undefined;extraManifests:readonly string[];onFallback?:(code:"live-plan-missing"|"stage-plan-missing"|"plan-empty"|"plan-dependent")=>void}>):ComponentSnapshotLockScopeV1{
 if(!input.pluginIds.size)return Object.freeze({kind:"scoped",manifests:input.extraManifests});
 if(input.livePlan===undefined){input.onFallback?.("live-plan-missing");return Object.freeze({kind:"unscoped"});}
 if(input.stagedPlan===undefined){input.onFallback?.("stage-plan-missing");return Object.freeze({kind:"unscoped"});}
 const plans=[input.livePlan,input.stagedPlan];
 if(plans.some(plan=>!plan.passes.length)){input.onFallback?.("plan-empty");return Object.freeze({kind:"unscoped"});}
 if(plans.some(plan=>!independentV1(plan))){input.onFallback?.("plan-dependent");return Object.freeze({kind:"unscoped"});}
 return Object.freeze({kind:"scoped",manifests:[...plans.flatMap(plan=>plan.passes.map(pass=>relative(input.repoRoot,pass.manifest).split(sep).join("/"))),DESCRIPTOR_EMITTER_MANIFEST_V1,...input.extraManifests]});
}

/** ✍️ Plans `components describe`: the admitted selection, its Cargo pass plan and the build options the driver run takes. */
export function componentsDescribePlanV1(input:Readonly<{repoRoot:string;mode:BuildMode;sameCheckout:boolean;platform:string;segments:readonly string[]}>){
 const {all,pluginIds,profile,facet,snapshotRoot,snapshotSources,minimumLaneFreeBytes,publishedEmitter}=componentsDescribeArgumentsV1(input.segments,input.mode);
 if(!input.sameCheckout||profile!==componentProfileV1(buildModePolicy(input.mode).cargoProfile))throw Error("Describe selection must match its actual Original workspace and mode");
 const emitterPin:DescriptorEmitterPinV1|undefined=publishedEmitter===undefined?undefined:descriptorEmitterPinArgumentsV1(publishedEmitter,input.mode,input.platform);
 const selected=all?undefined:new Set(pluginIds),plan=componentPassPlanV1(input.repoRoot,selected,input.mode);
 return Object.freeze({facet,profile:profile as ComponentProfileV1,selected,plan,emitterPin,minimumLaneFreeBytes,snapshotLockScoped:snapshotSources===true&&selected!==undefined,snapshotSources:snapshotSources===true?true as const:snapshotRoot});
}

/** 🪢️ The environment additions that make every capture of one run one snapshot: a run that no caller gave a step is its own step, owned by this process, so the descriptor emitter, the readmission describe and every component pass read the same frozen source. A step a caller declared is kept.
 * @see ./🧪️tests/🪢️run-step/🟦️.ts */
export function runSnapshotStepV1(environment:Readonly<Record<string,string|undefined>>,pid:number):Readonly<Record<string,string>>{
 return environment.SEMIO_SOURCE_SNAPSHOT_STEP&&environment.SEMIO_SOURCE_SNAPSHOT_OWNER?Object.freeze({}):Object.freeze({SEMIO_SOURCE_SNAPSHOT_STEP:"playground-run-"+pid,SEMIO_SOURCE_SNAPSHOT_OWNER:String(pid)});
}
/** 🩹️ The `components describe` selection of a readmission inside a running command: the named components, built from a captured snapshot so that neither the descriptor emitter nor a component reads the live tree while it compiles.
 * @see ./🧪️tests/🪢️run-step/🟦️.ts */
export function readmissionDescribeSegmentsV1(pluginIds:readonly string[]):readonly string[]{return Object.freeze([...pluginIds,"--snapshot-sources"]);}
/** 🧾️ The one line a finished `components describe` prints. */
export function componentsDescribeSummaryV1(described:number,profile:string,report:string):string{return `components describe: ${described} component(s) described from ${profile} bytes; report ${report}`;}
/** 🧾️ The one line a finished `components iterate` prints. */
export function iteratedComponentSummaryV1(pluginId:string,report:string):string{return `Iterated ${pluginId}; report ${report}`;}
/** 🔁️ Admits `components iterate` only from its actual prototype Original. */
export function requireIterateComponentOriginalV1(input:Readonly<{sameCheckout:boolean;buildMode:string}>):void{
 if(!input.sameCheckout||input.buildMode!=="prototype")throw Error("Iterated component requires its actual prototype Original");
}

/** 🎯️ Admits the source a component closure run builds from before anything is prepared: the held cut, a retained managed snapshot, a fresh capture or the live tree. */
export function componentClosureStartV1(input:Readonly<{repoRoot:string;authoritySourceRoot:string;mode:string;facet:string;retainedClaim:boolean;retainedFactoryClaim?:boolean;retainedEmitter:boolean;emitterHeld:boolean;emitterPin:boolean;cutSourceRoot?:string;snapshotSources?:true|string;admitRetainedEmitter?:()=>void;managed:(path:string)=>boolean}>){
 requireRetainedComponentBuildV1({retained:input.retainedClaim,factory:input.retainedFactoryClaim,emitter:input.retainedEmitter,mode:input.mode,facet:input.facet,emitterHeld:input.emitterHeld,emitterPin:input.emitterPin});
 const cut=input.cutSourceRoot,source=input.snapshotSources;
 if(input.retainedClaim&&source!==undefined&&source!==cut)throw Error("Exact retained component snapshot required");
 input.admitRetainedEmitter?.();
 const requested=typeof source==="string"?source:undefined;
 if(input.authoritySourceRoot!==input.repoRoot&&requested!==undefined&&requested!==input.authoritySourceRoot)throw Error("Component snapshot must match the Original source root");
 if(requested!==undefined&&!input.managed(requested))throw Error("Retained component snapshot must be a managed checkout directory");
 const sourceRoot=cut??requested??input.authoritySourceRoot,prepareLive=cut===undefined&&sourceRoot===input.repoRoot;
 return Object.freeze({requested,sourceRoot,prepareLive,capture:prepareLive&&source===true,hold:requested!==undefined&&cut===undefined});
}

/** 🗺️ Names where the component plan of a closure run comes from: the held authority, the captured source image or the live tree. */
export function componentClosurePlanSourceV1(input:Readonly<{repoRoot:string;sourceRoot:string;authority:boolean}>):"authority"|"snapshot"|"live"{
 return input.authority?"authority":input.sourceRoot!==input.repoRoot?"snapshot":"live";
}

/** 🏃️ Fixes the driver run of a component closure once its source root is known (after any capture) and its plan is planned. */
export function componentClosureRunV1(input:Readonly<{repoRoot:string;authoritySourceRoot:string;mode:string;sourceRoot:string;snapshotSources?:true|string;retainedClaim:boolean;plan:PlanShapeV1}>){
 if(input.retainedClaim&&!independentV1(input.plan))throw Error("Independent retained component plan required");
 const moved=input.sourceRoot!==input.repoRoot;
 return Object.freeze({sourceTargets:moved,snapshotSources:moved&&input.sourceRoot!==input.authoritySourceRoot?input.sourceRoot:input.snapshotSources,describeMode:input.mode==="release"?"verify" as const:"local" as const});
}
