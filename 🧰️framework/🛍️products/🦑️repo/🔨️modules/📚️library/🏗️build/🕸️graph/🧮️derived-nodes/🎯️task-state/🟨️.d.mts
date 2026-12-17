import type {MemoStoreV1} from "../🟨️.mjs";
import type {CasStoreV1} from "../../../🗄️cas/🗃️store/🟦️.ts";

type LeaseV1=<T>(body:()=>Promise<T>)=>Promise<T>;
type KeyV1=string|null;
type TaskV1=Readonly<{root:string;target:string;declaration:unknown;dependsOn:Iterable<string>}>;
type RecorderV1=Readonly<{
 record(workspace:string,entries:Iterable<Readonly<{id:string;key:KeyV1|undefined}>>):Promise<void>;
 upToDate(workspace:string,keys:ReadonlyMap<string,KeyV1>):Promise<Set<string>>;
}>;

export const TASK_STATE_POLICY_V1:Readonly<{version:1;maximumTasks:number}>;
/** 🔑️ Computes keys in dependency order for a verified workspace graph. */
export function taskKeysV1(options:{graph:Pick<MemoStoreV1,"key"|"getMany">;tasks:ReadonlyMap<string,TaskV1>;order:readonly string[];environment?:object;forwarded?:readonly unknown[];signal?:AbortSignal}):Promise<Map<string,KeyV1>>;
/** 🧾️ Reads and writes task-success pointers against the host content store. */
export function createTaskRecorderV1(options:{directory:string;cas:Pick<CasStoreV1,"put"|"has"|"touch">;now?:()=>number;leased?:LeaseV1}):RecorderV1;
/** 🏭️ Opens workspace task state under the graph image's shared lease. */
export function createHostTaskStateV1(options:{cas:CasStoreV1;signal:AbortSignal;settle:(options:{workspaceRoot:string;cacheRoot:string;blobs:CasStoreV1})=>{graph:MemoStoreV1;releaseFiles():void}}):(workspace:{root:string})=>Promise<Readonly<{graph:MemoStoreV1;recorder:RecorderV1;leased:LeaseV1}>>;
