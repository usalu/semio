import schema from "../🧬️schema/🔣️.json" with {type:"json"};

/** 🎟️ Recognizes only declared source-cut options. */
export function sourceCutOptionV1(value:unknown):boolean{
 const policy=schema.$defs.PlaygroundProtocol.const;
 const digest=new RegExp(schema.$defs.PlaygroundRequest.properties.sourceCutDigest.pattern,"u");
 return value===policy.sourceCutFlag||value===policy.sourceCutGisFlag||typeof value==="string"&&[policy.sourceCutGisDigestPrefix,policy.sourceCutFlag+"="].some(prefix=>value.startsWith(prefix)&&digest.test(value.slice(prefix.length)));
}

/** 🧷️ The command line that resumes a run on the cut it captured: the trailing source-cut option names the digest (`--source-cut` becomes `--source-cut=<digest>`, `--source-cut=gis` becomes `--source-cut=gis@<digest>`), a command line that already names a digest or carries no cut option is left alone (`undefined`).
 * @see ../🧬️schema/🔣️.json the declared flags */
export function sourceCutResumeArgumentsV1(argv:readonly string[],digest:string):readonly string[]|undefined{
 const policy=schema.$defs.PlaygroundProtocol.const,last=argv.at(-1),named=last===policy.sourceCutFlag?policy.sourceCutFlag+"="+digest:last===policy.sourceCutGisFlag?policy.sourceCutGisDigestPrefix+digest:undefined;
 return named===undefined||!sourceCutOptionV1(named)?undefined:[...argv.slice(0,-1),named];
}
