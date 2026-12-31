import {existsSync,realpathSync} from "node:fs";
import {homedir,tmpdir,userInfo} from "node:os";
import {basename,dirname,isAbsolute,join,relative,resolve,sep} from "node:path";
import {hostCapacityDirectoryV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/📖️status/🟦️.ts";
import snapshotSchema from "../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🧬️schema/🔣️.json" with {type:"json"};
import {STAGE_OVERLAY_FOLDER_V1} from "../../🚉️land/🎭️stage-run/🏷️identity/🟦️.ts";
import poolSchema from "../../🚉️land/🎭️stage-run/🎰️pool/🧬️schema/🔣️.json" with {type:"json"};
import slotPolicy from "../../🚉️land/🪟️overlay/🎰️slots/🔣️.json" with {type:"json"};
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

const policy=schema.const,short=snapshotSchema.definitions.Protocol.const.shortBase;
export type ScratchCheckoutReasonV1=keyof typeof policy.reasons;
export type ScratchCheckoutFactsV1=Readonly<{workspace:string;also?:readonly string[];environment:Readonly<Record<string,string|undefined>>;temporary?:readonly string[];home?:string}>;
export const SCRATCH_CHECKOUT_EXIT_V1=policy.exitCode;

const real=(path:string):string=>{try{return realpathSync(path);}catch{const parent=dirname(path);return parent===path?resolve(path):join(real(parent),basename(path));}};
const inside=(parent:string,path:string):boolean=>{const rest=relative(parent,path);return rest===""||!rest.startsWith(".."+sep)&&rest!==".."&&!isAbsolute(rest);};
const spellings=(path:string):readonly string[]=>[resolve(path),real(resolve(path))];
const belowScratch=(path:string):boolean=>policy.scratchSegments.some(segments=>(sep+resolve(path)+sep).includes(sep+join(...segments)+sep));
const temporaryOf=(temporary?:readonly string[]):readonly string[]=>(temporary??[tmpdir(),...policy.temporaryDirectories]).flatMap(spellings);
const inTemporary=(path:string,temporary:readonly string[]):boolean=>temporary.some(parent=>inside(parent,path));
const entryAt=(path:string):string=>join(real(dirname(resolve(path))),basename(resolve(path)));
const throwaway=(path:string,temporary:readonly string[]):boolean=>belowScratch(entryAt(path))||inTemporary(entryAt(path),temporary);
const slotFolder=new RegExp("^(?:"+poolSchema.definitions.Policy.const.prefix+"|"+slotPolicy.prefix+"-)[0-9]+$","u"),shortHash=new RegExp("^[0-9a-f]{"+short.hashCharacters+"}$","u");
const overlayName=(path:string):boolean=>(STAGE_OVERLAY_FOLDER_V1.test(basename(path))||slotFolder.test(basename(path)))&&shortHash.test(basename(dirname(path)))&&[short.homeDirectory,short.chosenDirectory].includes(basename(dirname(dirname(path))));
const inStageOverlay=(path:string):boolean=>{for(let at=resolve(path);;at=dirname(at)){if(overlayName(at)||existsSync(join(at,policy.overlayMarker)))return true;if(dirname(at)===at)return false;}};

/** 📍️ Why the place of a checkout makes it a copy, or `undefined`; the place is where its path really leads, so the real checkout behind a link stays real and a copy behind a link stays a copy. */
function placeReason(path:string,temporary:readonly string[]):ScratchCheckoutReasonV1|undefined{
 const at=real(resolve(path));
 if(belowScratch(at))return "scratch-checkout";
 if(inStageOverlay(at))return "stage-overlay";
 return inTemporary(at,temporary)?"temporary-checkout":undefined;
}

/** 🧭️ Every checkout a process acts for: the named ones and, on a source snapshot, the live checkout it was cut from. */
const checkoutsOf=(facts:ScratchCheckoutFactsV1):readonly string[]=>[facts.workspace,...facts.also??[],...facts.environment[policy.liveRootEnvironment]?[facts.environment[policy.liveRootEnvironment]!]:[]];
const accountHome=():string=>{try{return userInfo().homedir;}catch{return homedir();}};
const foreignLedger=(facts:ScratchCheckoutFactsV1):boolean=>{
 const named=facts.environment[policy.capacityEnvironment];
 return named!==undefined&&named!==""&&real(resolve(named))!==real(hostCapacityDirectoryV1({...facts.environment,[policy.capacityEnvironment]:undefined},process.platform,facts.home??accountHome()));
};

/** 🗑️ Whether the entry at a path really lies below a scratch or temporary folder, so nothing of the machine is lost with it; what a link on the way leads to counts, the link itself is an entry of its own folder. */
export function throwawayPathV1(path:string,temporary?:readonly string[]):boolean{return throwaway(path,temporaryOf(temporary));}

/** 🧱️ Why a process is one of a copy (a scratch, test or stage checkout, or one that does not use the machine's own ledger), or `undefined` for a real one. A source snapshot is none: it is judged by its place, which is no copy's, and by the live checkout it works for. */
export function scratchCheckoutReasonV1(facts:ScratchCheckoutFactsV1):ScratchCheckoutReasonV1|undefined{
 const temporary=temporaryOf(facts.temporary),set=(names:readonly string[])=>names.map(name=>facts.environment[name]).filter((value):value is string=>value!==undefined&&value!=="");
 for(const checkout of checkoutsOf(facts)){const reason=placeReason(checkout,temporary);if(reason!==undefined)return reason;}
 if(set(policy.ledgerEnvironment).some(path=>throwaway(path,temporary)))return "scratch-ledger";
 if(set(policy.homeEnvironment).some(path=>throwaway(path,temporary)))return "scratch-home";
 if(set(policy.homeEnvironment).length===0)return "missing-home";
 return foreignLedger(facts)?"foreign-ledger":undefined;
}

/** 🏠️ Whether a target is a copy's own to remove: a throwaway path, or one inside the checkout that is the copy. */
export function copyOwnsV1(target:string,facts:ScratchCheckoutFactsV1):boolean{
 const temporary=temporaryOf(facts.temporary);
 if(throwaway(target,temporary))return true;
 return checkoutsOf(facts).filter(checkout=>placeReason(checkout,temporary)!==undefined).some(checkout=>inside(real(resolve(checkout)),real(resolve(target))));
}

/** 🗣️ One text of the guard in one language. */
export function scratchCheckoutTextV1(language:"en"|"de",key:"dryRun"|"planned"|"skipped",reason:ScratchCheckoutReasonV1,values:Readonly<Record<string,string>>={}):string{
 return Object.entries(values).reduce((text,[name,value])=>text.replace("{"+name+"}",value),policy[key][language].replace("{reason}",policy.reasons[reason][language]));
}

/** 🚧️ Whether a `repo cache` command line removes something. */
export function cacheCommandCollectsV1(args:readonly string[]):boolean{
 if(args.includes("--dry-run")||args.includes("--help"))return false;
 if(args[0]==="gc"||args[0]==="dedupe")return true;
 return args[0]==="cas"&&(args[1]==="gc"||args[1]==="adopt");
}

/** 🛑️ Why this `repo cache` command may not really run, or `undefined`. A copy may still collect what is its own: `gc --offline` over named areas whose directories all lie inside it, or over a `--store` that does. */
export function cacheCollectionRefusalV1(args:readonly string[],facts:ScratchCheckoutFactsV1,areaDirectory:(id:string)=>string|undefined):ScratchCheckoutReasonV1|undefined{
 if(!cacheCommandCollectsV1(args))return undefined;
 const reason=scratchCheckoutReasonV1(facts);
 if(reason===undefined)return undefined;
 const areas=args.filter(flag=>flag.startsWith("--area=")).flatMap(flag=>flag.slice(7).split(",")),store=args.find(flag=>flag.startsWith("--store="))?.slice(8);
 const own=(path:string):boolean=>spellings(resolve(facts.workspace,path)).every(row=>spellings(facts.workspace).some(root=>inside(root,row)));
 if(args[0]!=="gc"||areas.length===0)return reason;
 if(store!==undefined)return areas.every(id=>id==="cargo-unit-hashes")&&(own(store)||throwawayPathV1(store,facts.temporary))?undefined:reason;
 return args.includes("--offline")&&areas.every(id=>{const directory=areaDirectory(id);return directory!==undefined&&own(directory);})?undefined:reason;
}

/** 🚧️ What a `repo cache` command line becomes in this checkout: unchanged, or in a copy that was asked to remove the same as a dry run, saying so in the asked language with the command to run in the real checkout, and ending with the code of the policy. */
export function copyCollectionPlanV1(args:readonly string[],facts:ScratchCheckoutFactsV1,areaDirectory:(id:string)=>string|undefined,language:"en"|"de"):Readonly<{args:readonly string[];said?:string;exitCode?:number}>{
 const reason=cacheCollectionRefusalV1(args,facts,areaDirectory);
 if(reason===undefined)return{args};
 return{args:[...args,"--dry-run"],said:scratchCheckoutTextV1(language,"planned",reason,{command:"repo cache "+args.join(" ")}),exitCode:SCRATCH_CHECKOUT_EXIT_V1};
}
