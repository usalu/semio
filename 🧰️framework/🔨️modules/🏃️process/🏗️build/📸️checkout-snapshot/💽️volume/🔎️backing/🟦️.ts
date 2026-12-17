import {wholeDiskOfV1,type ImageRowV1} from "../../../../💿️image-detach/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

export type OverlayBackingKindV1="verified"|"image"|"mount"|"mapping"|"changed"|"unreadable";
export const OVERLAY_BACKING_KINDS_V1=Object.freeze(schema.definitions.Verdict.enum);
export type OverlayBackingSampleV1=Readonly<{image:Readonly<{path:string;device:string;inode:string;links:string;regular:boolean;symlink:boolean}>;mount:Readonly<{path:string;device:string;inode:string;directory:boolean;symlink:boolean;marked:boolean;node:string;nodeDevice:string;nodeBlock:boolean}>;homeDevice:string;rows:readonly ImageRowV1[]}>;
export type OverlayBackingVerdictV1=Readonly<{kind:OverlayBackingKindV1}>;

const unique=(values:readonly string[])=>new Set(values).size===values.length;
const mapping=(sample:OverlayBackingSampleV1):ImageRowV1|undefined=>{
 const rows=sample.rows.filter(row=>row.image===sample.image.path||row.mounts.includes(sample.mount.path));
 if(rows.length!==1)return undefined;
 const row=rows[0]!;
 return row.image===sample.image.path&&row.mounts.filter(path=>path===sample.mount.path).length===1&&row.devices.length>0&&row.devices.every(device=>/^\/dev\/disk[0-9]+$/u.test(device))&&row.devices.includes(wholeDiskOfV1(sample.mount.node))&&unique(row.devices)&&unique(row.mounts)&&!sample.rows.some(other=>other!==row&&other.devices.some(device=>row.devices.includes(device)))?row:undefined;
};
const imageValid=(sample:OverlayBackingSampleV1)=>sample.image.regular&&!sample.image.symlink&&sample.image.links==="1";
const mountValid=(sample:OverlayBackingSampleV1)=>sample.mount.directory&&!sample.mount.symlink&&sample.mount.marked&&sample.mount.device!==sample.homeDevice&&sample.mount.nodeBlock&&/^\/dev\/disk[0-9]+(?:s[0-9]+)*$/u.test(sample.mount.node)&&sample.mount.device===sample.mount.nodeDevice;
const sameRow=(a:ImageRowV1,b:ImageRowV1)=>a.image===b.image&&JSON.stringify([...a.devices].sort())===JSON.stringify([...b.devices].sort())&&JSON.stringify([...a.mounts].sort())===JSON.stringify([...b.mounts].sort());
const sameImage=(a:OverlayBackingSampleV1["image"],b:OverlayBackingSampleV1["image"])=>a.path===b.path&&a.device===b.device&&a.inode===b.inode&&a.links===b.links&&a.regular===b.regular&&a.symlink===b.symlink;
const sameMount=(a:OverlayBackingSampleV1["mount"],b:OverlayBackingSampleV1["mount"])=>a.path===b.path&&a.device===b.device&&a.inode===b.inode&&a.directory===b.directory&&a.symlink===b.symlink&&a.marked===b.marked&&a.node===b.node&&a.nodeDevice===b.nodeDevice&&a.nodeBlock===b.nodeBlock;

/** 🔎️ Compares two complete observations; an image may contain multiple whole devices, but only one row may name its image or mount. */
export function verifyOverlayBackingV1(before:OverlayBackingSampleV1,after:OverlayBackingSampleV1):OverlayBackingVerdictV1{
 if(!imageValid(before)||!imageValid(after))return {kind:"image"};
 if(!mountValid(before)||!mountValid(after))return {kind:"mount"};
 const first=mapping(before),last=mapping(after);if(!first||!last)return {kind:"mapping"};
 if(!sameImage(before.image,after.image)||!sameMount(before.mount,after.mount)||before.homeDevice!==after.homeDevice||!sameRow(first,last))return {kind:"changed"};
 return {kind:"verified"};
}

