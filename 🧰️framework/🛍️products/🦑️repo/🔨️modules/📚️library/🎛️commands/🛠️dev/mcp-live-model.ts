import {isAbsolute,resolve} from "node:path";

type ModelPassRequestV1=Readonly<{profile:"prototype"|"release";facet:"model";generated:readonly (readonly string[])[];passes:readonly Readonly<{selected:readonly string[];freshLane:false}>[]}>;
/** 🧩️ Prepares exactly the observed live publisher with the production generated-input plan. */
export async function stageLiveMcpModelV1(input:Readonly<{workspace:string;catalogRoot:string|undefined;selection:Readonly<{root:string;catalogRoot:string;pluginId:string}>;mode:"prototype"|"release";signal:AbortSignal}>,ports:Readonly<{generated:(variant:string)=>Promise<readonly (readonly string[])[]>;model:(request:ModelPassRequestV1)=>Promise<void>}>):Promise<void>{
 input.signal.throwIfAborted();
 if(!isAbsolute(input.workspace)||!input.catalogRoot||!isAbsolute(input.catalogRoot)||input.selection.root!==resolve(input.workspace)||input.selection.catalogRoot!==resolve(input.catalogRoot)||!input.selection.pluginId)throw Error("Exact live MCP model publisher required");
 const generated=await ports.generated(input.selection.pluginId);input.signal.throwIfAborted();
 await ports.model({profile:input.mode,facet:"model",generated,passes:[{selected:[input.selection.pluginId],freshLane:false}]});input.signal.throwIfAborted();
}
