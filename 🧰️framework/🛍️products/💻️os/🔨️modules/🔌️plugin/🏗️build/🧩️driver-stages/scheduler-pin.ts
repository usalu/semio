import {prepareRepositoryCargoSchedulerV1} from "../../../../../🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🧰️native-helpers/🟦️.ts";
import {withRepositorySchedulerPinV1} from "../../../../../🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/📌️executable/scheduler.ts";
import type {RepositoryCompilerStoreV1} from "../../../../../🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🟦️.ts";
import type {ScriptInvocation} from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import type {ResourceLeaseControl} from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";

const portsV1={prepare:prepareRepositoryCargoSchedulerV1,pin:withRepositorySchedulerPinV1};
/** 📌️ Retains the source-proven scheduler in product custody across its compiler consumer. */
export async function withComponentSchedulerPinV1<T>(input:Readonly<{workspace:string;sourceRoot:string;invocation:ScriptInvocation;control:ResourceLeaseControl;store:RepositoryCompilerStoreV1}>,body:(scheduler:string,control:ResourceLeaseControl)=>Promise<T>,ports:typeof portsV1=portsV1):Promise<T>{
 const source=await ports.prepare(input.invocation,input.control,input.workspace,input.store,input.sourceRoot);
 return ports.pin({workspace:input.workspace,sourceRoot:input.sourceRoot,invocation:input.invocation,control:input.control,source},body);
}
