import {existsSync} from "node:fs";
import {landLiveTextV1} from "../../../📖️live-read/🟦️.ts";
import {join,posix,relative,sep} from "node:path";
import {runtimeParseTomlV1} from "../../../../../../../../../📦️packages/🟦️typescript/⚙️runtime/📄️parse/🟦️.ts";
import {cargoLockOwnerInputsV1} from "../../../../../../../../../🔨️modules/🏃️process/🦀️cargo-workspace/🔒️lock/🟦️.ts";
import {cargoLockMemberManifestsV1} from "../../../../../../../../../🔨️modules/🏃️process/🦀️cargo-workspace/🔒️lock/members.ts";
import limitsPolicy from "../../../../🚧️limits/🔣️.json" with {type:"json"};
import {synchronousLimitsInventoryV1} from "../../../../🚧️limits/📁️inventory/🟦️.ts";
import {limitsAllRootsV1} from "../../../../🚧️limits/🟦️.ts";
import schema from "../../🧬️schema/🔣️.json" with {type:"json"};

type Table=Record<string,any>;
const rule=schema.definitions.Lock.const;
const read=(root:string,path:string):Table|undefined=>{try{return runtimeParseTomlV1(landLiveTextV1(join(root,path))) as Table;}catch{return undefined;}};
const relativeV=(root:string,path:string):string=>relative(root,path).split(sep).join("/");

/** 🪡️ The manifests of the members of one workspace (a lone package is its own member), as checkout-relative paths of the manifests that exist; `*` globs and `exclude` as Cargo reads them.
 * @see https://doc.rust-lang.org/cargo/reference/workspaces.html */
export function stageLockMembersV1(root:string,directory:string,manifest:Table,inventory?:readonly string[]):readonly string[]{
 const space=manifest.workspace as Table|undefined,own=posix.join(directory,rule.manifest);
 if(space===undefined)return [own];
 const members=cargoLockMemberManifestsV1(root,directory,space,inventory);
 return manifest.package===undefined?members:[...new Set([own,...members])].sort();
}

/** 🫧️ The workspaces of one tree and the manifests that decide each lock: every workspace root, every lone package with a lock, and every `extra` manifest that no root owns; the inputs are the members, their path dependencies, the owning roots and the Cargo configuration.
 * @see ../../../../../../../../🔨️modules/🏃️process/🦀️cargo-workspace/🔒️lock/🟦️.ts the input closure of one lock */
export function stageLockWorkspacesV1(root:string,manifests:readonly string[],extra:readonly string[]=[],readManifest:(path:string)=>Table|undefined=path=>read(root,path)):ReadonlyMap<string,Readonly<{members:readonly string[];inputs:ReadonlySet<string>}>>{
 const found=new Map<string,readonly string[]>(),owned=new Set<string>(),parsed=new Map<string,Table|undefined>(),documents=new Map<string,unknown>();
 for(const path of manifests){
  const manifest=readManifest(path);parsed.set(path,manifest);
  if(manifest!==undefined)documents.set(join(root,path),manifest);
  if(manifest?.workspace!==undefined){const members=stageLockMembersV1(root,posix.dirname(path),manifest,manifests);found.set(posix.dirname(path),members);for(const member of members)owned.add(member);}
 }
 for(const path of manifests){
  const directory=posix.dirname(path);
  if(found.has(directory)||parsed.get(path)===undefined)continue;
  if(existsSync(join(root,directory,rule.lock))||(extra.includes(path)&&!owned.has(path)))found.set(directory,[path]);
 }
 return new Map([...found].sort(([left],[right])=>left<right?-1:1).map(([directory,members])=>[directory,{members,inputs:new Set(cargoLockOwnerInputsV1(join(root,directory),members.map(path=>join(root,path)),root,documents).map(path=>relativeV(root,path)).filter(path=>!path.startsWith("..")))}]));
}


/** 🔒️ The manifests of every Cargo workspace of the checkout that owns or decides a `Cargo.lock`, derived from the limits inventory exactly as `repo stage lock` and the land lock check read it, so `repo run workspace:deps-cargo`, the stage and the land gate can never disagree about which workspaces exist.
 * @see ../🟦️.ts stageLockV1 the regeneration of those locks */
export function cargoLockOwnerManifestsV1(root:string):readonly string[]{
 const manifests=synchronousLimitsInventoryV1(root,limitsAllRootsV1(root),limitsPolicy).manifests;
 return [...stageLockWorkspacesV1(root,manifests).keys()].map(directory=>posix.join(directory,rule.manifest));
}
