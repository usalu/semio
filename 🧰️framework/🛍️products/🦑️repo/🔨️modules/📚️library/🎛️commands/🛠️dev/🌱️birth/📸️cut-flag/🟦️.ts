import schema from "../🧬️schema/🔣️.json" with {type:"json"};

/** 🎟️ Recognizes only declared source-cut options. */
export function sourceCutOptionV1(value:unknown):boolean{
 const policy=schema.$defs.PlaygroundProtocol.const;
 return value===policy.sourceCutFlag||value===policy.sourceCutGisFlag||typeof value==="string"&&value.startsWith(policy.sourceCutFlag+"=")&&new RegExp(schema.$defs.PlaygroundRequest.properties.sourceCutDigest.pattern,"u").test(value.slice(policy.sourceCutFlag.length+1));
}
