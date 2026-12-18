import schema from"./🧬️schema/🔣️.json"with{type:"json"};

export{schema};
const policy=Object.freeze({...schema.definitions.Policy.const}),messages=schema.definitions.Messages.const;
const head=(args:readonly string[]):number=>{const boundary=args.indexOf(policy.delimiter);return boundary<0?args.length:boundary;};

/** 🎬️ Reads the Cargo subcommand after a `+toolchain` selector, global flags and their values; `undefined` when none is named. */
export function cargoLockedSubcommandV1(args:readonly string[]):string|undefined{
 const end=head(args);
 for(let index=0;index<end;index++){
  const argument=args[index]!;
  if(argument.startsWith("-")){if(policy.valueFlags.includes(argument))index++;continue;}
  if(!argument.startsWith("+"))return argument;
 }
 return undefined;
}

/** 🔒️ Tells whether a Cargo invocation is the explicit lock operation, the only one allowed to write a `Cargo.lock`. */
export function cargoLockOperationV1(args:readonly string[]):boolean{return policy.lockOperations.includes(cargoLockedSubcommandV1(args)??"");}

/** 🧷️ Adds `--locked` to every lockfile-reading Cargo subcommand so a build, check, test, doc, run or metadata fails on a stale lock instead of rewriting it; the explicit lock operation, unknown subcommands and invocations that already carry `--locked` or `--frozen` keep their arguments; the flag stands before the `--` delimiter.
 * @see ./🧬️schema/🔣️.json */
export function lockedCargoArgumentsV1(args:readonly string[]):readonly string[]{
 const subcommand=cargoLockedSubcommandV1(args),end=head(args);
 if(subcommand===undefined||!policy.reading.includes(subcommand)||args.slice(0,end).some(word=>policy.satisfiedBy.includes(word)))return args;
 return Object.freeze([...args.slice(0,end),policy.flag,...args.slice(end)]);
}

/** 🚫️ The refusal texts of a lock the build must not rewrite (`outOfDate`: it lags its manifests; `registryChanged`: the minimal refresh would change a registry or git package), in both languages and naming the explicit lock command. */
export function cargoLockTextsV1(key:"outOfDate"|"registryChanged",workspace:string,manifest:string):Readonly<Record<"en"|"de",string>>{
 const command=policy.lockCommand.replace("{manifest}",manifest),fill=(template:string)=>template.replace("{workspace}",workspace).replace("{command}",command);
 return Object.freeze({en:fill(messages[key].en),de:fill(messages[key].de)});
}

/** 🚫️ The `outOfDate` refusal of {@link cargoLockTextsV1}. */
export function cargoLockOutOfDateTextsV1(workspace:string,manifest:string):Readonly<Record<"en"|"de",string>>{return cargoLockTextsV1("outOfDate",workspace,manifest);}

const registryEntries=(text:string):string[]=>{
 const rows:string[]=[];
 for(const block of text.split("[[package]]").slice(1)){
  const field=(name:string)=>new RegExp("^"+name+' = "([^"]*)"',"m").exec(block)?.[1]??"",source=field("source");
  if(policy.pathOnly.sourcePrefixes.some(prefix=>source.startsWith(prefix)))rows.push(JSON.stringify(policy.pathOnly.key.map(field)));
 }
 return rows.sort();
};

/** 🧭️ Tells whether a refreshed lock only keeps or prunes registry and git entries: every (name, version, source, checksum) after the refresh was already pinned before it, so nothing was added or changed and a pinned yanked version survives, while workspace path crates may change freely.
 * @see ./🧬️schema/🔣️.json (`Policy.pathOnly`) */
export function cargoLockPathOnlyV1(before:string,after:string):boolean{const pinned=new Set(registryEntries(before));return registryEntries(after).every(row=>pinned.has(row));}
