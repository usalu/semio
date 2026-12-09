import {createHash} from "node:crypto";
import {statSync} from "node:fs";
import {homedir} from "node:os";
import path from "node:path";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import {landOverlayVolumeBaseV1,landOverlayVolumeOfHomeV1} from "../💽️volume/🟦️.ts";

const protocol=schema.definitions.Protocol.const,short=protocol.shortBase;

/** 🧭️ The device of the nearest existing ancestor of a path, `undefined` when none can be read. */
export function checkoutDeviceOfV1(directory:string):number|undefined{
 for(let at=path.resolve(directory);;at=path.dirname(at)){
  try{return statSync(at).dev;}catch{if(path.dirname(at)===at)return undefined;}
 }
}

/** 🪞️ The ONE short parent of everything a checkout materializes outside itself: the cut store (`<parent>/c`), the snapshot lanes (`<parent>/s`) and the scratch overlays (`<parent>/o-*`), so every clone source and its overlay sit on one volume and a cut becomes an overlay by a near-zero clone. On the repo-owned overlay volume (`<home>/.lv/o/<4 hex>`) where the platform has one, else the variable of the protocol, when set, still wins, else the first of `<home>/.l` and `<checkout parent>/.l` that sits on the device of the checkout (a clone cannot cross devices), else `<home>/.l`; always `/<4 hex>` below. Works with the home and path conventions of Windows, Linux and macOS alike.
 * @see ./../🧬️schema/🔣️.json
 * @see ../💽️volume/🟦️.ts */
export function checkoutShortParentV1(root:string,environment:Readonly<Record<string,string|undefined>>=process.env,home:string=homedir(),deviceOf:(path:string)=>number|undefined=checkoutDeviceOfV1,flavor:Pick<typeof path,"join"|"dirname"|"resolve">=path,volumeOf:(home:string)=>string|undefined=landOverlayVolumeOfHomeV1):string{
 const chosen=environment[short.variable],hash=createHash("sha256").update(root).digest("hex").slice(0,short.hashCharacters),volume=volumeOf(home);
 if(volume!==undefined)return landOverlayVolumeBaseV1(volume,root,chosen?flavor.resolve(chosen):undefined);
 if(chosen)return flavor.resolve(chosen,short.chosenDirectory,hash);
 const candidates=[flavor.join(home,short.homeDirectory),flavor.join(flavor.dirname(flavor.resolve(root)),short.homeDirectory)],device=deviceOf(root);
 return flavor.join((device===undefined?undefined:candidates.find(candidate=>deviceOf(candidate)===device))??candidates[0]!,hash);
}

/** 🗂️ The folder that holds the checkout snapshots (the Cargo build roots) of one checkout: `<short parent>/c`, beside the lanes of the source snapshot and on the same volume. */
export const checkoutSnapshotShortBaseV1=(workspace:string,environment:Readonly<Record<string,string|undefined>>=process.env,home?:string,deviceOf?:(path:string)=>number|undefined,flavor:Pick<typeof path,"join"|"dirname"|"resolve"|"sep">=path,volumeOf?:(home:string)=>string|undefined):string=>flavor.join(checkoutShortParentV1(flavor.resolve(workspace),environment,home,deviceOf,flavor,volumeOf),protocol.directory);

/** 📏️ The absolute directory prefix every snapshot file is materialized below, `<base>/<longest id>/` with the separator of the platform. */
export const checkoutSnapshotMaterializationPrefixV1=(workspace:string,environment:Readonly<Record<string,string|undefined>>=process.env,home?:string,deviceOf?:(path:string)=>number|undefined,flavor:Pick<typeof path,"join"|"dirname"|"resolve"|"sep">=path,volumeOf?:(home:string)=>string|undefined):string=>flavor.join(checkoutSnapshotShortBaseV1(workspace,environment,home,deviceOf,flavor,volumeOf),"0".repeat(protocol.idCharacters))+flavor.sep;
