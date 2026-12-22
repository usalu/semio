import {MCP_BINARY_TARGET,mcpStagingTargetV1} from "../../../../../../../../../💻️os/🔨️modules/🌉️mcp/📦️binary/🎯️staging/🟦️.ts";
import stagingSchema from "../../../../../../../../../💻️os/🔨️modules/🌉️mcp/📡️stdio/🏗️staging/🧬️schema/🔣️.json" with {type:"json"};
import {rootDevMcpBuildRequestV1,rootDevMcpModelBuildRequestV1,rootDevMcpModelConfigurationV1} from "../../../../../../🎛️commands/🛠️dev/🌱️birth/🟦️.ts";
import schema from "../../../../../../🎛️commands/🛠️dev/🌱️birth/🧬️schema/🔣️.json" with {type:"json"};

/** 🎟️ Recognizes the exact issued live MCP command and its selected launch. */
export function isMcpDarwinBirthCallerV1(original:Readonly<{arguments:readonly string[];selection:readonly string[];launches:readonly (readonly string[])[];buildMode?:string}>,root:string,originalRoot:string):boolean{
 const args=original.arguments,request=JSON.stringify(args),protocol=schema.$defs.Protocol.const;
 if(root!==originalRoot||args[0]!=="repo"||JSON.stringify(original.selection)!==request||!original.launches.some(launch=>JSON.stringify(launch)===request))return false;
 const model=rootDevMcpModelBuildRequestV1(args.slice(1));
 if(rootDevMcpBuildRequestV1(args.slice(1))||model!==null){
  const mode=original.buildMode;if(mode!=="prototype"&&mode!=="release")return false;
  let catalog:string|undefined;try{catalog=model===null?undefined:rootDevMcpModelConfigurationV1(root).catalogTarget;}catch{return false;}
  const targets=[mcpStagingTargetV1(MCP_BINARY_TARGET,mode),...stagingSchema.definitions.Producer.const.prerequisites.map(row=>row.target),...catalog?[mcpStagingTargetV1(catalog,mode)]:[]];
  return targets.every(target=>original.launches.some(launch=>JSON.stringify(launch)===JSON.stringify(["repo","run",target,protocol.outputFlag])));
 }
 return protocol.prefix.every((word,index)=>args[index+1]===word)&&!args.some(word=>protocol.helpFlags.includes(word));
}
