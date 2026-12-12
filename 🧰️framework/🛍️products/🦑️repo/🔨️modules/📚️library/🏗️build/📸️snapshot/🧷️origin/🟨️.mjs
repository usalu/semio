import {mkdirSync,readFileSync,realpathSync,renameSync,writeFileSync} from "node:fs";
import {basename,dirname,isAbsolute,join,normalize} from "node:path";
import policy from "../🔣️.json" with {type:"json"};
import schema from "./🧬️schema/🔣️.json" with {type:"json"};
import { refuseBuildV1 } from "../../📖️texts/🟦️.ts";

const rules=schema.definitions.Policy.const,names=policy.environment,digestPattern=new RegExp(schema.definitions.Receipt.properties.digest.pattern,"u");
const physical=path=>{try{return realpathSync(path);}catch{return normalize(path);}};
const read=file=>{const text=readFileSync(file,"utf8");if(text.length>rules.maximumReceiptBytes)throw refuseBuildV1("invalid","snapshot.bounded-snapshot-receipt-required");return text;};
const atomic=(file,text)=>{mkdirSync(dirname(file),{recursive:true});const temporary=`${file}.${process.pid}.tmp`;writeFileSync(temporary,text);renameSync(temporary,file);};

/** 🧷️ The receipt file a snapshot root declares its origin in: the sibling `<lane>.receipt.json` of the lane folder, the file the door writes before it starts a command in the snapshot.
 * @see ./🧪️tests/🟦️.ts */
export function snapshotReceiptFileV1(root){return join(dirname(root),basename(root)+rules.receiptSuffix);}

/** 🧷️ The receipt file of a lane inside the snapshot store `base`. */
export function snapshotReceiptFileOfLaneV1(base,lane){return join(base,lane+rules.receiptSuffix);}

/** 🧭️ The origin a snapshot root declares, or nothing for a live checkout: the receipt beside the lane folder names this very folder as its root-mode snapshot and an absolute, different live root. A receipt that is missing, oversized, unparseable, of another folder or of another mode declares nothing, so a live checkout is never taken for a snapshot. */
export function snapshotOriginOfRootV1(root,readFile=read){
 if(typeof root!=="string"||!isAbsolute(root))return undefined;
 const file=snapshotReceiptFileV1(root);let value;
 try{value=JSON.parse(readFile(file));}catch{return undefined;}
 if(value===null||typeof value!=="object"||value.version!==1||value.mode!=="root"||typeof value.digest!=="string"||!digestPattern.test(value.digest))return undefined;
 if(typeof value.liveRoot!=="string"||typeof value.snapshotRoot!=="string"||!isAbsolute(value.liveRoot)||!isAbsolute(value.snapshotRoot))return undefined;
 if(physical(value.snapshotRoot)!==physical(root)||physical(value.liveRoot)===physical(root))return undefined;
 return Object.freeze({digest:value.digest,liveRoot:value.liveRoot,snapshotRoot:value.snapshotRoot,receiptFile:file});
}

/** 🏠️ The snapshot root a command stands in, read from the receipt its environment declares (`SEMIO_SOURCE_SNAPSHOT_RECEIPT`), or nothing outside a snapshot. A command may rewrite its own `SEMIO_WORKSPACE_ROOT` to the live checkout, so the receipt, not the variable, names the snapshot a child run must stand in.
 * @see ./🧪️tests/🟦️.ts */
export function snapshotRootOfEnvironmentV1(environment,readFile=read){
 const file=environment[names.receipt];
 if(typeof file!=="string"||!isAbsolute(file))return undefined;
 let value;
 try{value=JSON.parse(readFile(file));}catch{return undefined;}
 const root=value===null||typeof value!=="object"?undefined:value.snapshotRoot;
 return typeof root==="string"&&snapshotOriginOfRootV1(root,readFile)!==undefined?root:undefined;
}

/** 🔗️ The variables that bind a command to its snapshot: the marker (digest), the live root, the receipt, both workspace roots at the snapshot, and the machine state of the live checkout (a declaration of the machine is kept), so no partition, lease or tool image is taken from the snapshot folder. */
export function snapshotViewBindingV1(view,environment={}){
 const declared=environment[rules.machineStateEnvironment];
 return Object.freeze({[names.marker]:view.digest,[names.liveRoot]:view.liveRoot,[names.receipt]:view.receiptFile,...Object.fromEntries(rules.workspaceEnvironment.map(name=>[name,view.snapshotRoot])),[rules.machineStateEnvironment]:typeof declared==="string"&&isAbsolute(declared)?normalize(declared):join(view.liveRoot,rules.machineStateFolder)});
}

/** 🧪️ The complete environment of a command that runs in a snapshot root: `environment` with the binding of the view on top. */
export function snapshotViewEnvironmentV1(view,environment){return {...environment,...snapshotViewBindingV1(view,environment)};}

/** 📌️ Declares a held snapshot to commands that will run in it (the compile health round, the broken sweep): writes the receipt beside the lane folder (atomically) and answers the root, the digest and the binding to merge into the environment of the child. */
export function snapshotHeldViewV1(receipt,base,lane,environment={},write=atomic){
 if(receipt.mode!=="root")throw refuseBuildV1("invalid","snapshot.root-mode-snapshot-required");
 const view={digest:receipt.digest,liveRoot:receipt.liveRoot,snapshotRoot:receipt.snapshotRoot,receiptFile:snapshotReceiptFileOfLaneV1(base,lane)};
 write(view.receiptFile,JSON.stringify({version:1,...receipt}));
 return Object.freeze({root:view.snapshotRoot,digest:view.digest,environment:snapshotViewBindingV1(view,environment)});
}

/** 🏠️ Adopts the declared origin when a command starts inside a snapshot root without the binding (an operator in the snapshot folder, a job that was started there): the binding is merged into `environment` before the machine state is declared, so the state, the leases and the tools are the live checkout's. Nothing happens in a live checkout or when the command already runs bound to a live root. */
export function snapshotAdoptOriginV1(root,environment=process.env,readFile=read){
 if(environment[names.liveRoot]!==undefined)return undefined;
 const view=snapshotOriginOfRootV1(root,readFile);
 if(view===undefined)return undefined;
 Object.assign(environment,snapshotViewBindingV1(view,environment));
 return view;
}
