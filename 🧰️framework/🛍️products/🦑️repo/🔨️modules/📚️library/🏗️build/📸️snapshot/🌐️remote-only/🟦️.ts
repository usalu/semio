import {journalMachineV1,journalSettleV1} from "../../📜️change-journal/🟦️.ts";
import {storeGateTextV1,type StoreGateAccessV1} from "../../../../../../../🔨️modules/📁️filesystem/🔌️store-gate/🟦️.ts";
import {SnapshotRefusalV1} from "../🎯️source/🟦️.ts";
import {snapshotTextV1} from "../📖️texts/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

const policy=schema.definitions.Policy.const;

/** 🌐️ How the shared fleet store answers a remote-only source admission: the typed access of the store gate. */
export type SnapshotRemoteAccessV1=StoreGateAccessV1;

/** 🚫️ Whether `repo test-file <args>` must be refused for the access of the shared fleet store: it asks `--remote-only`, no dry run or affected selection, only known flags (before the separator) and at least one path, and the store does not answer (anything but `ok` or `unknown`). Pure.
 * @see ./🧬️schema/🔣️.json */
export function snapshotRemoteOnlyRefusalV1(args:readonly string[],access:SnapshotRemoteAccessV1):boolean{
 const marker=args.indexOf(policy.separator),head=marker<0?args:args.slice(0,marker),tail=marker<0?[]:args.slice(marker+1).filter(argument=>argument!==policy.separator);
 const flags=head.filter(argument=>argument.startsWith("--")),paths=[...head.filter(argument=>!argument.startsWith("-")),...tail];
 return !(policy.open as readonly string[]).includes(access)&&flags.includes(policy.flag)&&!flags.some(flag=>(policy.excluding as readonly string[]).includes(flag))&&flags.every(flag=>(policy.known as readonly string[]).includes(flag))&&paths.length>0;
}

/** 🔌️ The access of the shared fleet store of this checkout, settled within the deadline of the store gate: the reason it is skipped, `ok` when it answers and `unknown` when the checkout names no store. */
export async function snapshotRemoteAccessV1(root:string,environment:NodeJS.ProcessEnv):Promise<SnapshotRemoteAccessV1>{
 const skipped=await journalSettleV1(root,environment);
 return skipped!==undefined?skipped.access:journalMachineV1(root,environment)===undefined?"unknown":"ok";
}

/** 🛑️ Refuses a remote-only `test-file` whose shared fleet store does not answer, before anything is admitted or captured; only a command that could be refused asks the store. `access` is the seam of the question.
 * @throws SnapshotRefusalV1 with the reason of the store gate in the chosen languages (both when none is chosen) */
export async function snapshotRequireRemoteStoreV1(request:Readonly<{root:string;operation:readonly string[];environment:NodeJS.ProcessEnv}>,access:(root:string,environment:NodeJS.ProcessEnv)=>Promise<SnapshotRemoteAccessV1>=snapshotRemoteAccessV1):Promise<void>{
 const args=request.operation.slice(1);
 if(request.operation[0]!==policy.operation||!snapshotRemoteOnlyRefusalV1(args,"missing"))return;
 const verdict=await access(request.root,request.environment);
 if(!snapshotRemoteOnlyRefusalV1(args,verdict))return;
 const languages=request.environment.SEMIO_LANGUAGE==="de"?["de"] as const:request.environment.SEMIO_LANGUAGE==="en"?["en"] as const:["en","de"] as const;
 throw new SnapshotRefusalV1(languages.map(language=>snapshotTextV1(language,"remote.refused",{reason:storeGateTextV1(verdict)[language]})).join("\n"));
}
