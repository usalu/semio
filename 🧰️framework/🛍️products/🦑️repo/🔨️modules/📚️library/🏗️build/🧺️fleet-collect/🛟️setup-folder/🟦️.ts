import {createHash} from "node:crypto";
import {join} from "node:path";
import type {Stats} from "node:fs";
import {FLEET_COLLECT_POLICY_V1 as P,fleetCollectBothV1,type FleetCollectClassOutcomeV1,type FleetCollectItemV1,type FleetCollectKeptV1} from "../🟦️.ts";

/** 🔌️ What the class touches: a look that follows no link, the real place of a folder, the text of a program file and the making of one folder; nothing lists and nothing removes. */
export type SetupFolderPortsV1=Readonly<{home:string;origin:string|undefined;installed:string;sealed:string;lstat(path:string):Pick<Stats,"isDirectory"|"isSymbolicLink">|undefined;realpath(path:string):string;read(path:string):Uint8Array|undefined;mkdir(path:string):void}>;

/** 🛟️ How the setup folder of a machine stands: `setup-unprotected` is a real folder that a clean-up of the mesh could take. Pure apart from the looks of its ports.
 * @see ../🧪️tests/🛟️setup-folder/🐍️.py */
export function setupFolderStateV1(ports:SetupFolderPortsV1):Readonly<{name:string;path:string;state:"setup-no-origin"|"setup-missing"|"setup-no-folder"|"setup-was-protected"|"setup-unprotected"}>{
 const rule=P.setupFolder,origin=ports.origin,known=origin!==undefined&&new RegExp(rule.origin,"u").test(origin),name=rule.name.replace("{origin}",known?origin:"?"),path=join(ports.home,name);
 if(!known)return{name,path,state:"setup-no-origin"};
 const found=ports.lstat(path);
 if(found===undefined)return{name,path,state:"setup-missing"};
 if(found.isSymbolicLink()||!found.isDirectory()||ports.realpath(path)!==join(ports.realpath(ports.home),name))return{name,path,state:"setup-no-folder"};
 return{name,path,state:ports.lstat(join(path,rule.mark))===undefined?"setup-unprotected":"setup-was-protected"};
}

/** 🛟️ The explicit class `setup-folder`: puts one empty folder `.git` into the setup folder of this machine (`<home>/semio-<origin>-setup`), because the older clean-up of the mesh spares a folder that holds one, and names the version and checksum of the installed mesh program and of the copy the start program keeps, without their contents. Nothing is listed, removed or overwritten, no other path can be asked for, and a dry run only says how the folder stands.
 * @see ../../../../🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/🚨️emergency/🧽️reclaim/🟨️.mjs */
export function protectSetupFolderV1(ports:SetupFolderPortsV1,input:Readonly<{dryRun:boolean;signal?:AbortSignal;report?(line:string):void}>):FleetCollectClassOutcomeV1{
 input.signal?.throwIfAborted();
 const items:FleetCollectItemV1[]=[],keptItems:FleetCollectItemV1[]=[],found=setupFolderStateV1(ports);
 if(found.state==="setup-unprotected"&&!input.dryRun){ports.mkdir(join(found.path,P.setupFolder.mark));items.push({path:found.name,bytes:0,reason:"setup-protected"});}
 else keptItems.push({path:found.name,bytes:0,reason:found.state});
 for(const [place,directory] of [["installed",ports.installed],["sealed",ports.sealed]] as const)for(const file of P.setupFolder[place]){
  const data=ports.read(join(directory,...file.split("/"))),version=data===undefined?undefined:new RegExp(P.setupFolder.version,"u").exec(Buffer.from(data).toString("utf8"))?.[1];
  keptItems.push({path:`${place} ${file}${version===undefined?"":` ${version}`}${data===undefined?"":` sha256:${createHash("sha256").update(data).digest("hex")}`}`,bytes:data?.length??0,reason:data===undefined?"program-missing":"program-copy"});
 }
 for(const row of [...items,...keptItems])input.report?.(fleetCollectBothV1("item.kept",{path:row.path,bytes:`${row.bytes} B`,reason:fleetCollectBothV1(`reason.${row.reason}`)}));
 const kept:FleetCollectKeptV1[]=[...new Set(keptItems.map(row=>row.reason))].map(reason=>({reason,count:keptItems.filter(row=>row.reason===reason).length,bytes:0}));
 return{bytes:0,kept,keptItems,items};
}
