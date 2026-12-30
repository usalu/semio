import {homedir} from "node:os";
import {adoptCasV1,casPlacesOfWorkspaceV1,type CasAdoptionV1} from "../🧲️adopt/🟦️.ts";
import {casAreasOfWorkspaceV1} from "../📂️areas/🟦️.ts";
import {collectCasV1,formatCasCollectionV1,readCasCensusV1,readCasUsageHintV1} from "../🧹️collector/🟦️.ts";
import {casBudgetCapBytesV1,casPartitionPolicyForV1,casKeepFreeBytesV1,casPartitionUsedFractionV1,casRefusalCapBytesV1,casReserveFloorBytesV1,casReserveStateV1,measureCasPartitionV1,type CasPartitionV1} from "../🌡️partition/🟦️.ts";
import {casSliceHeldTextV1,readCasSliceStateV1} from "../✂️slice/🟦️.ts";
import {CAS_POLICY_V1,casTextV1} from "../🧬️schema/🟦️.ts";
import {casRootV1} from "../🗃️store/🟦️.ts";
import {ensureCasVolumeV1} from "../🧊️volume/🟦️.ts";
import { refuseBuildV1 } from "../../📖️texts/🟦️.ts";
import { resolveLanguageV1 } from "../../../../../../../🔨️modules/⚙️runtime/🗣️language/🟦️.ts";
import { CATALOG_LANGUAGES_V1 } from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🗣️language/📖️catalog/🟦️.ts";

/** 🔌️ What `cache cas` needs from its host: workspace, environment, output and the runner's cancellation and progress. */
export type CasCommandContextV1=Readonly<{workspace:string;environment:Readonly<Record<string,string|undefined>>;write(line:string):void;home?:string;externalBytes?:number;partition?(root:string):CasPartitionV1|undefined}>;
/** 🔌️ The cancellation and progress ports of the runner this command shares with `cache gc`. */
export type CasCommandPortsV1=Readonly<{signal:AbortSignal;progress(stage:string):Promise<void>}>;

/** 🏠️ The user home an environment declares (`HOME`, else `USERPROFILE`); none means the environment is not a real user session and the host store is left alone. */
export const casHomeOfV1=(environment:Readonly<Record<string,string|undefined>>):string|undefined=>environment.HOME||environment.USERPROFILE||undefined;

/** 📣️ The one-line report of an adoption in the requested language. */
export function formatCasAdoptionV1(result:CasAdoptionV1,language:"en"|"de"):string{
 return casTextV1(result.dryRun?"previewAdoption":"adopted",language,{linked:result.linked,objects:result.objects,savedMib:Math.round(result.savedBytes/1048576*10)/10,failed:result.failed,partial:result.partial?casTextV1("partial",language):""});
}

/** ⚖️ The census, the usage hint and the policy a store is judged by: the declared policy with the ceiling of the machine budget, the role cap and the reserve of the measured partition and the newest known usage applied; the one derivation shared by `repo cache cas` and `repo cache gc`, so both enforce the same limit. */
export async function casJudgementV1(root:string,partition:CasPartitionV1|undefined){
 const [census,hint]=await Promise.all([readCasCensusV1(root),readCasUsageHintV1(root)]),latest=hint&&(!census||hint.atMs>=census.atMs)?hint:census;
 return{census,hint,policy:casPartitionPolicyForV1(CAS_POLICY_V1,partition,latest?.bytes)};
}

/** ⌨️ `repo cache cas status|adopt|gc|volume [--dry-run] [--unreferenced] [--json] [--language=en|de]` reports the host store and partition, puts its plain directory in place (`volume`), shares eligible files, or collects host objects and graph memo files toward the low watermarks; `gc --unreferenced` removes only the objects no holder, pin, lease or hard link references and that are older than the in-flight grace, never a held entry. Source inventories count toward the cap. Progress and cancellation come from the runner ports. The collection works on a full disk by deleting before it writes. */
export async function runCasCommandV1(args:readonly string[],context:CasCommandContextV1,ports:CasCommandPortsV1):Promise<number>{
 const operation=args[0],flags=args.slice(1),language=resolveLanguageV1(CATALOG_LANGUAGES_V1,flags,context.environment).language,json=flags.includes("--json"),dryRun=flags.includes("--dry-run"),unreferenced=flags.includes("--unreferenced");
 if((operation!=="status"&&operation!=="gc"&&operation!=="adopt"&&operation!=="volume")||flags.some(flag=>!["--json","--dry-run","--unreferenced"].includes(flag)&&!flag.startsWith("--language=")))throw refuseBuildV1("failed","cas.usage-cache-cas-status-adopt-gc-volume");
 if(unreferenced&&operation!=="gc")throw refuseBuildV1("failed","cas.unreferenced-belongs-to-gc");
 const home=context.home??casHomeOfV1(context.environment)??homedir(),root=casRootV1(context.environment,process.platform,home),policy=CAS_POLICY_V1,gib=(bytes:number):number=>Math.round(bytes/1073741824*100)/100;
 if(operation==="volume"){const plan=await ensureCasVolumeV1(root,{say:context.write,signal:ports.signal});return plan.refusal?1:0;}
 const partition=operation==="adopt"?undefined:(context.partition??measureCasPartitionV1)(root);
 const {census,hint,policy:selected}=operation==="adopt"?{census:undefined,hint:undefined,policy}:await casJudgementV1(root,partition);
 if(operation==="status"){
  const at=Date.now(),percent=(fraction:number):number=>Math.round(fraction*1000)/10;
  const usage={objects:census?.objects??0,bytes:census?.bytes??hint?.bytes??0},contentBytes=census?census.contentBytes:hint?.contentBytes,content=contentBytes===undefined?{}:{contentBytes};
  const partitionLine=partition?casTextV1("statusPartition",language,{partition:partition.partition,usedPercent:percent(casPartitionUsedFractionV1(partition)),freeGib:gib(partition.freeBytes),highPercent:percent(selected.partition.highUsedFraction),lowPercent:percent(selected.partition.lowUsedFraction),criticalPercent:percent(selected.partition.criticalUsedFraction)}):undefined;
  const effective=selected.capBytes,transient={leased:census?.classes.leased.objects??0,expired:census?.classes.expired.objects??0};
  const referencedBytes=census?census.classes.pinned.bytes+census.classes.held.bytes+census.classes.leased.bytes:0,unreferencedBytes=census?census.classes.expired.bytes+census.classes.unreferenced.bytes:0;
  const holders=census?[...census.holders.map(row=>({kind:row.kind,holder:row.holder,label:row.label,entries:row.entries,digests:row.objects,bytes:row.bytes})),{kind:"inputs" as const,holder:"transient-inputs",label:"transient-inputs",entries:0,digests:census.classes.leased.objects,bytes:census.classes.leased.bytes}]:[];
  const censusLine=census?casTextV1("statusCensus",language,{age:Math.max(0,Math.round((at-census.atMs)/1000)),...Object.fromEntries(Object.entries(census.classes).map(([kind,row])=>[kind,gib(row.bytes)]))}):casTextV1("statusNoCensus",language);
  const holderLines=census?[casTextV1("statusHolders",language,{holders:holders.length,referenced:gib(referencedBytes),unreferenced:gib(unreferencedBytes)}),...holders.map(row=>casTextV1("statusHolder",language,{kind:row.kind,label:row.label,entries:row.entries,digests:row.digests,gib:gib(row.bytes),note:""}))]:[];
  const collectionLine=hint===undefined?casTextV1("statusNoCollection",language):casTextV1("statusCollection",language,{age:Math.max(0,Math.round((at-hint.atMs)/60000)),gib:gib(hint.bytes)});
  const{blocked}=await readCasSliceStateV1(root),heldLine=blocked===undefined?undefined:casSliceHeldTextV1(blocked,language,policy);
  const contentLine=casTextV1(contentBytes===undefined?"statusContentUnmeasured":"statusContent",language,{usedGib:gib(usage.bytes),...contentBytes===undefined?{}:{contentGib:gib(contentBytes)}});
  const capLine=casTextV1("statusCap",language,{role:partition?.role??policy.sizing.defaultRole,effectiveGib:gib(effective),capGib:gib(casBudgetCapBytesV1(policy,partition)),heldGib:gib(selected.heldCapBytes??effective),highGib:gib(effective*policy.highWatermark),lowGib:gib(effective*policy.lowWatermark),incrementGib:gib(policy.incrementBytes),transient:transient.leased+transient.expired,leaseMinutes:Math.round(policy.requesterLeaseMs/60000)});
  const reserve=partition?casReserveStateV1(policy,partition):undefined,roleRow=policy.sizing.roles.find(row=>row.id===(partition?.role??policy.sizing.defaultRole))!;
  const reserveLine=reserve?casTextV1(reserve.distanceBytes<0?"statusReserveBreached":"statusReserve",language,{reserveGib:gib(reserve.reserveBytes),role:roleRow.id,percent:roleRow.reservePercent,floorGib:gib(casReserveFloorBytesV1(policy,roleRow,partition!.totalBytes)),freeGib:gib(reserve.freeBytes),distanceGib:gib(Math.abs(reserve.distanceBytes))}):undefined;
  const keepBytes=partition?casKeepFreeBytesV1(policy,partition):0,refusalBytes=keepBytes?casRefusalCapBytesV1(policy,partition!,census&&(!hint||census.atMs>hint.atMs)?census.bytes:hint?.bytes):0;
  const keepLine=keepBytes?casTextV1("statusKeepFree",language,{keepGib:gib(keepBytes),refusalGib:gib(refusalBytes)}):undefined;
  context.write(json?JSON.stringify({version:1,root,role:partition?.role??policy.sizing.defaultRole,...reserve?{reserveBytes:reserve.reserveBytes,reserveDistanceBytes:reserve.distanceBytes}:{},...keepBytes?{keepFreeBytes:keepBytes,refusalCapBytes:refusalBytes}:{},capBytes:policy.capBytes,budgetCapBytes:casBudgetCapBytesV1(policy,partition),heldCapBytes:selected.heldCapBytes??effective,effectiveCapBytes:effective,highWatermarkBytes:Math.floor(effective*policy.highWatermark),lowWatermarkBytes:Math.floor(effective*policy.lowWatermark),incrementBytes:policy.incrementBytes,transientLeaseMs:policy.transientLeaseMs,requesterLeaseMs:policy.requesterLeaseMs,transient,...blocked===undefined?{}:{sliceHeld:blocked},lastCollection:hint===undefined?null:{atMs:hint.atMs,bytes:hint.bytes,...hint.contentBytes===undefined?{}:{contentBytes:hint.contentBytes}},census:census??null,holders,referencedBytes,unreferencedBytes,...usage,...content,...partition?{partition:{...partition,usedFraction:casPartitionUsedFractionV1(partition)}}:{}},null,2):[casTextV1("status",language,{root,objects:usage.objects,usedGib:gib(usage.bytes),capGib:gib(effective),heldGib:gib(selected.heldCapBytes??effective)}),contentLine,censusLine,capLine,...reserveLine?[reserveLine]:[],...keepLine?[keepLine]:[],...holderLines,collectionLine,...heldLine===undefined?[]:[heldLine],...partitionLine?[partitionLine]:[]].join("\n"));
  return 0;
 }
 if(operation==="adopt"){
  const rows:Record<string,CasAdoptionV1>={};let scanned=0;
  for(const place of casPlacesOfWorkspaceV1(context.workspace)){
   const row=await adoptCasV1({root,places:[place],leave:casPlacesOfWorkspaceV1(context.workspace).map(other=>other.directory),signal:ports.signal,dryRun,progress:event=>ports.progress(casTextV1(dryRun?"previewAdopting":"adopting",language,{entries:scanned+event.entries,savedMib:Math.round(event.savedBytes/1048576*10)/10}))});
   rows[place.id]=row;scanned+=row.scanned;
  }
  const total=Object.values(rows).reduce((sum,row)=>({partial:sum.partial||row.partial,dryRun,scanned:sum.scanned+row.scanned,linked:sum.linked+row.linked,objects:sum.objects+row.objects,savedBytes:sum.savedBytes+row.savedBytes,failed:sum.failed+row.failed,skipped:Object.fromEntries(Object.entries(sum.skipped).map(([key,value])=>[key,value+row.skipped[key as keyof typeof row.skipped]])) as CasAdoptionV1["skipped"]}),{partial:false,dryRun,scanned:0,linked:0,objects:0,savedBytes:0,failed:0,skipped:{young:0,small:0,volatile:0,linked:0,device:0,mode:0,changed:0,clone:0}} as CasAdoptionV1);
  context.write(json?JSON.stringify({version:1,places:rows,total},null,2):[...Object.entries(rows).map(([id,row])=>id+": "+formatCasAdoptionV1(row,language)),formatCasAdoptionV1(total,language)].join("\n"));
  return 0;
 }
 const areas=unreferenced?[]:await casAreasOfWorkspaceV1(context.workspace,home),result=await collectCasV1({root,policy:selected,areas,role:"operator",waitMs:policy.lockWaitMs,unreferencedOnly:unreferenced,externalBytes:unreferenced?undefined:context.externalBytes,partition,signal:ports.signal,dryRun,progress:event=>ports.progress(casTextV1(unreferenced?(dryRun?"previewProgressUnreferenced":"progressUnreferenced"):dryRun?"previewProgress":"progress",language,{entries:event.entries,usedGib:gib(event.usedBytes),capGib:gib(selected.capBytes),freedMib:Math.round(event.freedBytes/1048576*10)/10}))});
 context.write(json?JSON.stringify({version:1,...result},null,2):formatCasCollectionV1(result,selected,language));
 return result.status==="locked"?1:0;
}
