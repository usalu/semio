import { refuseCachingV1 } from "../../../../../../../📖️texts/🟦️.ts";
import{validateJsonSchemaSubset}from"../../../../../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import schema from"../🧬️schema/🔣️.json"with{type:"json"};
const P=schema.definitions.Protocol.const;
type Inventory=Readonly<{identity:string;allocatedBytes:number;modified:number}>;
type Plan=Readonly<{availableBytes:number;minimumAvailableBytes:number;references:readonly string[];inventories:readonly Inventory[]}>;
/** 🧮️ Selects only unreferenced immutable inventories, largest allocation first, against the existing physical floor. */
export function planBuildGraphClosureRetirementV1(value:unknown):readonly string[]{if(validateJsonSchemaSubset(schema,value).length)throw refuseCachingV1("invalid","storage.closed-closure-retirement-plan-required");const plan=value as Plan,identities=new Set<string>();for(const row of plan.inventories){if(identities.has(row.identity))throw refuseCachingV1("invalid","storage.unique-closure-inventory-identity-required");identities.add(row.identity);}const kept=new Set(plan.references),selected:string[]=[];let available=plan.availableBytes;for(const row of [...plan.inventories].filter(row=>!kept.has(row.identity)).sort((a,b)=>b.allocatedBytes-a.allocatedBytes||a.modified-b.modified||(a.identity<b.identity?-1:a.identity>b.identity?1:0))){if(available>=plan.minimumAvailableBytes)break;selected.push(row.identity);available+=row.allocatedBytes;}return Object.freeze(selected);}
/** 🚦️ Distinguishes an authenticated rename window from a committed retirement's terminal absence. */
export function classifyBuildGraphRetirementStateV1(value:unknown):"prepared"|"committed"|"terminal"|"refuse"{if(validateJsonSchemaSubset(schema.definitions.RetirementState,value,schema).length)throw refuseCachingV1("invalid","storage.closed-graph-retirement-state-required");const state=value as{committed:boolean;original:string;retired:string;remaining:number};if(!state.committed&&state.original==="bound"&&state.retired==="absent")return"prepared";if(state.original!=="bound"&&state.retired==="bound")return"committed";if(state.committed&&state.original!=="bound"&&state.retired==="absent"&&state.remaining===0)return"terminal";return"refuse";}
/** 🪟️ Pure rule of the retirement window: after at least one completed step, the exclusive custody is handed back once the declared window has elapsed. */
export function closureRetirementWindowDueV1(startedMs:number,nowMs:number,iterations:number,windowMs:number):boolean{return iterations>0&&nowMs-startedMs>=windowMs;}
/** 💰️ Pure rule of the proof budget: every capture is charged against the cap on its own, never against the captures before it. */
export function closureCaptureWithinBudgetV1(captureBytes:readonly number[],maximumProofBytes:number=P.maximumProofBytes):boolean{return captureBytes.every(bytes=>Number.isSafeInteger(bytes)&&bytes>=0&&bytes<=maximumProofBytes);}
/** 🗓️ Selects whole selections for retirement, least recently written first (ties by identity), until the bytes of the remaining ones are at most the target: a selection that a live plan, a pin, a lease or its idle protection still references is never selected, whatever the target.
 * @see ../🗂️members/🧪️tests/♻️selections/🟦️.ts */
export function planBuildGraphSelectionRetirementV1(value:unknown):readonly string[]{
 if(validateJsonSchemaSubset(schema.definitions.SelectionPlan,value,schema).length)throw refuseCachingV1("invalid","storage.closed-selection-retirement-plan-required");
 const plan=value as Readonly<{targetBytes:number;units:readonly Readonly<{identity:string;bytes:number;newestMs:number;references:readonly string[]}>[]}>,identities=new Set<string>(),selected:string[]=[];
 let remaining=0;for(const unit of plan.units){if(identities.has(unit.identity))throw refuseCachingV1("invalid","storage.unique-selection-identity-required");identities.add(unit.identity);remaining+=unit.bytes;}
 for(const unit of[...plan.units].sort((a,b)=>a.newestMs-b.newestMs||(a.identity<b.identity?-1:a.identity>b.identity?1:0))){if(remaining<=plan.targetBytes)break;if(unit.references.length||!unit.bytes)continue;selected.push(unit.identity);remaining-=unit.bytes;}
 return Object.freeze(selected);
}
/** ♻️ Selects the owner checkpoint generations a pass retires: every generation with bytes that no living holder (or the caller) names, oldest first (ties by identity), unless written within the protected idle time; with no living holder only the newest written generation stays.
 * @see ../🗂️members/🧪️tests/♻️superseded-progress/🟦️.ts */
export function planSupersededProgressRetirementV1(value:unknown):readonly string[]{
 if(validateJsonSchemaSubset(schema.definitions.ProgressPlan,value,schema).length)throw refuseCachingV1("invalid","storage.closed-progress-retirement-plan-required");
 const plan=value as Readonly<{nowMs:number;protectedMs:number;allowNewest?:boolean;scopes:readonly Readonly<{identity:string;bytes:number;newestMs:number;holder:"live"|"dead"|"unknown"|"none"}>[]}>,identities=new Set<string>();
 for(const scope of plan.scopes){if(identities.has(scope.identity))throw refuseCachingV1("invalid","storage.unique-progress-identity-required");identities.add(scope.identity);}
 const order=(a:{newestMs:number;identity:string},b:{newestMs:number;identity:string})=>a.newestMs-b.newestMs||(a.identity<b.identity?-1:a.identity>b.identity?1:0);
 const current=plan.allowNewest||plan.scopes.some(scope=>scope.holder==="live")?undefined:[...plan.scopes].sort(order).at(-1);
 return Object.freeze(plan.scopes.filter(scope=>scope.holder==="dead"&&scope!==current&&scope.bytes>0&&plan.nowMs-scope.newestMs>=plan.protectedMs).sort(order).map(scope=>scope.identity));
}
/** 🔌️ The recorded plan of an interrupted retirement as seen on the mount of today: macOS hands an attached image a new device number at every attach, so the device part of each recorded identity and stamp is replaced by `device`; inode, mode, size and times stay as recorded and still bind every file and directory. */
export function rebaseBuildGraphRetirementDeviceV1<Plan extends Readonly<{identity:string;directories:readonly Readonly<{identity:string}>[];members:readonly Readonly<{stamp:string}>[]}>>(plan:Plan,device:string):Plan{const rebase=(recorded:string)=>device+recorded.slice(recorded.indexOf(":"));return{...plan,identity:rebase(plan.identity),directories:plan.directories.map(row=>({...row,identity:rebase(row.identity)})),members:plan.members.map(row=>({...row,stamp:rebase(row.stamp)}))};}
