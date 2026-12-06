import schema from "../🧬️schema/🔣️.json" with {type:"json"};

/** 🎟️ Recognizes only declared source-cut options. */
export function sourceCutOptionV1(value:unknown):boolean{
 const policy=schema.$defs.PlaygroundProtocol.const;
 const digest=new RegExp(schema.$defs.PlaygroundRequest.properties.sourceCutDigest.pattern,"u");
 return value===policy.sourceCutFlag||value===policy.sourceCutGisFlag||typeof value==="string"&&[policy.sourceCutGisDigestPrefix,policy.sourceCutFlag+"="].some(prefix=>value.startsWith(prefix)&&digest.test(value.slice(prefix.length)));
}
