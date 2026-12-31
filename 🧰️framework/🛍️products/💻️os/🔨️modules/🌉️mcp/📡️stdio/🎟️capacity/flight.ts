import {createHash,randomUUID} from "node:crypto";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

/** 🔑️ Binds a shared preparation to its workspace, native target, source closure and toolchain. */
export function mcpPreparationKeyV1(workspace:string,manifest:string,mode:string,source:string,toolchain:string,environment:readonly (readonly [string,string])[]):string{
 return createHash("sha256").update(JSON.stringify([workspace,manifest,mode,source,toolchain,environment])).digest("hex");
}

export type McpPreparationScheduleV1=(key:string,work:(signal:AbortSignal)=>Promise<void>,signal:AbortSignal)=>Promise<void>;

/** 🧠️ What outlives a finished preparation: whether the published program is still the one built from this identity, and the identity to keep once it held from start to end. */
export type McpFinishedPreparationV1=Readonly<{holds:(key:string)=>Promise<boolean>;keep:(key:string)=>Promise<void>}>;

/** 🔁️ Shares only a proven identity, prepares nothing when the finished preparation of this identity is still published, and repeats if its source changes while the publication is prepared. */
export async function runMcpPreparationFlightV1(identity:()=>Promise<string|undefined>,schedule:McpPreparationScheduleV1,work:(signal:AbortSignal)=>Promise<void>,signal:AbortSignal,progress:(line:string)=>void,finished?:McpFinishedPreparationV1):Promise<void>{
 for(let attempt=0;attempt<schema.definitions.Policy.const.maximumAttempts;attempt++){
  signal.throwIfAborted();
  const before=await identity();
  signal.throwIfAborted();
  if(before===undefined){await schedule("unverified:"+randomUUID(),work,signal);return;}
  if(finished&&await finished.holds(before)){progress("[semio-os-mcp] program inputs unchanged; the published program stays and nothing is built / Eingaben des Programms unverändert; das veröffentlichte Programm bleibt, nichts wird gebaut");return;}
  signal.throwIfAborted();
  await schedule(before,work,signal);
  signal.throwIfAborted();
  if(await identity()===before){await finished?.keep(before);return;}
  progress("[semio-os-mcp] preparation inputs changed; checking again");
 }
 throw Error("MCP preparation inputs kept changing");
}
