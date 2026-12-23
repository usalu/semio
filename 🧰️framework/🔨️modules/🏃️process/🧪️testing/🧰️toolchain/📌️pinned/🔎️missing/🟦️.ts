import protocol from "../🔣️.json" with {type:"json"};

const PATTERNS_V1:readonly RegExp[]=Object.values(protocol.messages.missingTool).map(text=>new RegExp(text.slice(0,text.indexOf("(")).replace(/[.*+?^${}()|[\]\\]/gu,"\\$&").replace("\\{tool\\}","([a-z0-9-]+)"),"u"));

/** 🧰️ The pinned test tool a runner output says is not provisioned on the host that ran the file (the `missingTool` message of the toolchain in either language), `undefined` otherwise: such a run judged the host, not the file.
 * @see ../🔣️.json */
export function missingPinnedToolV1(output:string):string|undefined{
 for(const pattern of PATTERNS_V1){const found=pattern.exec(output);if(found!==null)return found[1];}
 return undefined;
}
