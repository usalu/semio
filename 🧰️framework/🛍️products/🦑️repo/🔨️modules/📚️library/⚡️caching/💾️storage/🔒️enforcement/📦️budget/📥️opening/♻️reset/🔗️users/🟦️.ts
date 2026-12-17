import{lstatSync,readdirSync,readlinkSync}from"node:fs";
import{homedir}from"node:os";
import{dirname,join,resolve,sep}from"node:path";
import{nativeImageConsumersV1}from"../../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/📋️contract/🟦️.ts";
import{checkoutShortParentV1}from"../../../../../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🏠️short-base/🟦️.ts";

/** 🔗️ One thing that still resolves into an image: a consumer recorded in it (`nativeImageConsumersV1`) or the `node_modules` link of a retained snapshot root that points into it. */
export type DependencyImageUserV1=Readonly<{kind:string;path:string}>;
/** 🗂️ The folders below the short parent of a checkout whose children are snapshot roots: the sealed source snapshots and the checkout snapshots. */
export const DEPENDENCY_IMAGE_SNAPSHOT_FOLDERS_V1=Object.freeze(["s","c"]);

/** 🔎️ The roots among `roots` whose `node_modules` is a link that resolves below `directory`, the image directory: the sealed snapshot of a long run reads its dependencies through such a link, and nothing recorded inside the image names that snapshot. Pure over the filesystem, language-agnostic.
 * @see ./🧪️tests/🟦️.test.ts */
export function dependencyImageSnapshotLinksV1(directory:string,roots:readonly string[]):readonly DependencyImageUserV1[]{
 const image=resolve(directory)+sep,found:DependencyImageUserV1[]=[];
 for(const root of roots){
  const link=join(root,"node_modules");
  try{if(lstatSync(link).isSymbolicLink()&&(resolve(dirname(link),readlinkSync(link))+sep).startsWith(image))found.push({kind:"snapshot-link",path:link});}catch{}
 }
 return found;
}

/** 📚️ Every retained snapshot root of one checkout, the plain and the overlay short parent alike. */
export function dependencyImageSnapshotRootsV1(workspace:string,environment:Readonly<Record<string,string|undefined>>=process.env,home:string=homedir()):readonly string[]{
 const parents=new Set([checkoutShortParentV1(workspace,environment,home)]),roots:string[]=[];
 for(const parent of parents)for(const folder of DEPENDENCY_IMAGE_SNAPSHOT_FOLDERS_V1){
  const base=join(parent,folder);
  try{for(const entry of readdirSync(base,{withFileTypes:true}))if(entry.isDirectory())roots.push(join(base,entry.name));}catch{}
 }
 return roots;
}

/** 🛡️ Everything that still uses the image: its recorded consumers and the links of the retained snapshot roots. A whole retirement of an image with a user would delete a store a live run reads from underneath it. */
export function dependencyImageUsersV1(workspace:string,directory:string,environment:Readonly<Record<string,string|undefined>>=process.env,home:string=homedir(),mounted?:(directory:string)=>boolean):readonly DependencyImageUserV1[]{
 return[...nativeImageConsumersV1(directory,mounted),...dependencyImageSnapshotLinksV1(directory,dependencyImageSnapshotRootsV1(workspace,environment,home))];
}

/** 💬️ The reason a retirement declines while the image has users, nothing when it has none. */
export function dependencyImageUseReasonV1(users:readonly DependencyImageUserV1[]):string|undefined{
 return users.length===0?undefined:"in use by "+[...new Set(users.map(user=>user.kind))].sort().join(", ")+": "+users.slice(0,3).map(user=>user.path).join("; ");
}
