import schema from "../🧬️schema/🔣️.json" with {type:"json"};

/** 📸️ Canonicalizes the declared bare playground default before issuing its original authority. */
export function defaultPlaygroundSourceCutArgumentsV1(argv:readonly string[]):string[]{
 const policy=schema.$defs.PlaygroundProtocol.const;
 return argv.length===policy.operands&&policy.prefix.every((word,index)=>argv[index]===word)&&policy.defaultSourceCutOperands.every((word,index)=>argv[policy.prefix.length+index]===word)?[...argv,policy.sourceCutFlag]:[...argv];
}

/** 🧩️ Resolves the declared component scope to its plugin owners. */
export function sourceCutPluginsV1(scope:keyof typeof schema.$defs.PlaygroundProtocol.const.sourceCutScopes):readonly string[]{
 return schema.$defs.PlaygroundProtocol.const.sourceCutScopes[scope];
}

/** 🎟️ Recognizes only declared source-cut options. */
export function sourceCutOptionV1(value:unknown):boolean{
 const policy=schema.$defs.PlaygroundProtocol.const;
 const digest=new RegExp(schema.$defs.PlaygroundRequest.properties.sourceCutDigest.pattern,"u");
 return value===policy.sourceCutFlag||typeof value==="string"&&Object.keys(policy.sourceCutScopes).some(scope=>value===policy.sourceCutFlag+"="+scope||value.startsWith(policy.sourceCutFlag+"="+scope+"@")&&digest.test(value.slice((policy.sourceCutFlag+"="+scope+"@").length)))||typeof value==="string"&&value.startsWith(policy.sourceCutFlag+"=")&&digest.test(value.slice(policy.sourceCutFlag.length+1));
}

/** 🧷️ The command line that resumes a run on the cut it captured: the trailing source-cut option names the digest (`--source-cut` becomes `--source-cut=<digest>`, `--source-cut=gis` becomes `--source-cut=gis@<digest>`), a command line that already names a digest or carries no cut option is left alone (`undefined`).
 * @see ../🧬️schema/🔣️.json the declared flags */
export function sourceCutResumeArgumentsV1(argv:readonly string[],digest:string):readonly string[]|undefined{
 const policy=schema.$defs.PlaygroundProtocol.const,last=argv.at(-1),named=last===policy.sourceCutFlag?policy.sourceCutFlag+"="+digest:typeof last==="string"&&Object.keys(policy.sourceCutScopes).some(scope=>last===policy.sourceCutFlag+"="+scope)?last+"@"+digest:undefined;
 return named===undefined||!sourceCutOptionV1(named)?undefined:[...argv.slice(0,-1),named];
}
