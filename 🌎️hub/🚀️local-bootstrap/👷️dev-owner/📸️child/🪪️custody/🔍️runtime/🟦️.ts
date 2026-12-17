import {lstat,readdir,readlink,realpath,stat} from "node:fs/promises";
import {existsSync,readdirSync,realpathSync,statSync} from "node:fs";
import {isAbsolute,join,relative,sep} from "node:path";
import {observePhysicalFileV1} from "@semio-tech/framework-filesystem/observation";
import type {ScriptInvocation} from "@semio-tech/process/routing";
import {checkoutSnapshotProtocolV1,readCheckoutSnapshotRowsV1,readCheckoutSnapshotTableV1,requireCheckoutSnapshotRootV1,verifyCheckoutSnapshotV1} from "../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import {requirePinnedWorkspaceBindingsV1} from "../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/📸️cut/🔗️dependencies/🟦️.ts";
import overlaySchema from "../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/📸️cut/🪟️overlay/🧬️schema/🔣️.json" with {type:"json"};
import landPolicy from "../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🔣️.json" with {type:"json"};
import generatedDependencySchema from "../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🧬️schema/🔣️.json" with {type:"json"};
import {requireRetainedHubChildCustodyV1,type RetainedHubChildCustodyV1} from "../🟦️.ts";

const witness="✏️s/🔌️plugins/🏭️process/🧪️tests/👥️two-human/";
const entries=Object.freeze({browser:"🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️tests/👥️two-human/🟦️.ts",renderer:"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌱️birth/🎭️matrix-renderer/📡️transport/🚪️entry.ts",edit:witness+"process-two-peer-edit.ts",undo:witness+"process-two-peer-cross-undo.ts",journeys:witness+"process-two-peer-journeys.ts"});
export type RetainedProcessRuntimeEntryV1=keyof typeof entries;
/** 🧭️ Selects only a fixed Process witness from its held-source relative name. */
export function retainedProcessWitnessEntryV1(path:string):RetainedProcessRuntimeEntryV1{
 if(path===entries.edit)return "edit";if(path===entries.undo)return "undo";if(path===entries.journeys)return "journeys";throw Error("Declared retained Process witness required");
}
function requireLocalExternalBindingsV1(workspace:string,overlay:string,signal:AbortSignal):void{
 const live=realpathSync(workspace),held=realpathSync(overlay);let checked=0;
 const check=(from:string,to:string)=>{signal.throwIfAborted();if(++checked>overlaySchema.definitions.Policy.const.maximumBindings)throw Error("Bounded local dependency bindings required");const source=realpathSync(from),part=relative(live,source),first=part.split(sep)[0]!,workspacePackage=part!==""&&part!==".."&&!part.startsWith(".."+sep)&&!isAbsolute(part)&&first!=="node_modules"&&!Object.hasOwn(landPolicy.overlay.mirrors,first);if(!workspacePackage&&(!existsSync(to)||realpathSync(to)!==source))throw Error("Local external dependency binding changed");};
 const scan=(folder:string)=>{const source=join(live,folder,"node_modules"),target=join(held,folder,"node_modules");if(!existsSync(source))return;for(const entry of readdirSync(source,{withFileTypes:true})){if(entry.name===generatedDependencySchema.definitions.GeneratedDependencyCache.const)continue;const from=join(source,entry.name),to=join(target,entry.name);if(entry.name.startsWith("@")&&statSync(from).isDirectory())for(const name of readdirSync(from))check(join(from,name),join(to,name));else check(from,to);}};
 scan("");for(const entry of readdirSync(held,{withFileTypes:true}))if(entry.isDirectory()&&entry.name!=="node_modules")scan(entry.name);
}

/** 🔏️ Rechecks the held cut, overlay bytes, source links and locally pinned workspace bindings. */
export async function verifyRetainedProcessRuntimeOverlayV1(invocation:ScriptInvocation,custody:RetainedHubChildCustodyV1):Promise<void>{
 const held=requireRetainedHubChildCustodyV1(custody,invocation),signal=invocation.control.signal,root=await realpath(held.overlay),source=await requireCheckoutSnapshotRootV1(held.sourceRoot,held.workspace);signal.throwIfAborted();
 if(root!==held.overlay||source.digest!==held.digest)throw Error("Exact retained runtime roots required");
 const started=performance.now();let reported=started;const publish=async()=>{await invocation.control.publish({owner:invocation.policy.owner,command:"dev:process-matrix:runtime-proof",stage:"running",activity:{resource:"process:retained-runtime-proof",mode:"shared",elapsedMs:performance.now()-started}});};
 const progress=async(files:number)=>{signal.throwIfAborted();if(files%512===0)await invocation.control.yieldContinuation();if(performance.now()-reported>=3000){reported=performance.now();await publish();}};await publish();
 const sealed=await verifyCheckoutSnapshotV1(held.sourceRoot,{strictLinks:true,immutableFiles:true,signal,onProgress:progress});if(!sealed.ok||sealed.digest!==held.digest||sealed.extra.length)throw Error("Retained source cut bytes changed");
 const verified=await verifyCheckoutSnapshotV1(root,{signal,onProgress:progress});
 if(!verified.ok||verified.digest!==held.digest||verified.extra.some(name=>!name.split("/").includes("node_modules")))throw Error("Retained runtime overlay bytes changed");
 const table=await readCheckoutSnapshotTableV1(held.sourceRoot),links=new Map(table.rows().filter(row=>row.kind==="link"&&!row.path.split("/").includes("node_modules")).map(row=>[row.path,(row as {target:string}).target])),seen=new Set<string>(),policy=checkoutSnapshotProtocolV1();let count=0;
 const walk=async(directory:string):Promise<void>=>{for(const entry of await readdir(directory,{withFileTypes:true})){signal.throwIfAborted();if(++count>policy.maximumFiles*2)throw Error("Bounded retained runtime inventory required");if(entry.name==="node_modules"||policy.excludeEverywhere.includes(entry.name)||directory===root&&policy.excludeRootEntries.includes(entry.name))continue;const path=join(directory,entry.name),name=relative(root,path).split(sep).join("/");if(entry.isDirectory())await walk(path);else if(entry.isSymbolicLink()){const expected=links.get(name),target=await realpath(path),inside=relative(root,target);if(expected===undefined||await readlink(path)!==expected||!inside||inside===".."||inside.startsWith(".."+sep)||isAbsolute(inside))throw Error("Retained runtime source link changed");seen.add(name);}}};
 await walk(root);if(seen.size!==links.size)throw Error("Retained runtime source link missing");const localDependencies=await realpath(join(held.workspace,"node_modules")),boundDependencies=await lstat(join(root,"node_modules"));if(!(await stat(localDependencies)).isDirectory()||!boundDependencies.isDirectory()||boundDependencies.isSymbolicLink())throw Error("Actual local runtime dependency bindings required");requirePinnedWorkspaceBindingsV1(held.workspace,root);requireLocalExternalBindingsV1(held.workspace,root,signal);if((await requireCheckoutSnapshotRootV1(held.sourceRoot,held.workspace)).digest!==held.digest)throw Error("Original retained runtime rows changed");signal.throwIfAborted();requireRetainedHubChildCustodyV1(custody,invocation);await publish();
}

/** 📌️ Resolves only a declared runtime file whose overlay and retained bytes match the sealed row. */
export async function requireRetainedProcessRuntimeEntryV1(invocation:ScriptInvocation,custody:RetainedHubChildCustodyV1,entry:RetainedProcessRuntimeEntryV1):Promise<string>{
 const held=requireRetainedHubChildCustodyV1(custody,invocation);if(!Object.hasOwn(entries,entry))throw Error("Declared retained runtime entry required");if((await requireCheckoutSnapshotRootV1(held.sourceRoot,held.workspace)).digest!==held.digest)throw Error("Original retained runtime rows required");const path=entries[entry],rows=await readCheckoutSnapshotRowsV1(held.sourceRoot),expected=rows.get(path);if(!expected)throw Error("Sealed retained runtime entry required");
 const signal=invocation.control.signal,check=()=>signal.throwIfAborted(),observation={maxBytes:1048576,maxWork:1024,chunkBytes:65536,cancelled:()=>signal.aborted,remainingMs:()=>invocation.control.remainingMilliseconds()??60000,onProgress:check},source=join(held.sourceRoot,path),overlay=join(held.overlay,path);
 const [left,right]=await Promise.all([observePhysicalFileV1(source,observation),observePhysicalFileV1(overlay,observation)]);if(left.sha256!==expected||right.sha256!==expected)throw Error("Retained runtime entry bytes changed");const root=await lstat(held.overlay);if(!root.isDirectory()||root.isSymbolicLink()||(await requireCheckoutSnapshotRootV1(held.sourceRoot,held.workspace)).digest!==held.digest)throw Error("Physical retained runtime overlay required");check();requireRetainedHubChildCustodyV1(custody,invocation);return overlay;
}
