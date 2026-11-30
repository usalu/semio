import{existsSync}from"node:fs";
import{isAbsolute,join,relative,resolve,sep}from"node:path";
import{registerTicketWriterV1}from"../🛡️ticket-output-guard/🟦️.ts";
import schema from"./🧬️schema/🔣️.json"with{type:"json"};

/** 🖊️ Which `repo` commands register as live writers of their ticket and how the ticket is found.
 * @see ./🧬️schema/🔣️.json */
export const DRIVER_WRITERS_POLICY_V1=schema.definitions.Policy.const;

export type DriverInvocationV1=Readonly<{root:string;args:readonly string[];environment:Readonly<Record<string,string|undefined>>;cwd?:string;verb?:string}>;
export type DriverWritersWorldV1=Readonly<{exists?:(path:string)=>boolean;register?:typeof registerTicketWriterV1}>;

const folderOf=(root:string,base:string,candidate:string):string|undefined=>{
 if(candidate===""||candidate.includes("\0"))return undefined;
 const inside=relative(resolve(root),resolve(base,candidate));
 if(inside===""||inside.startsWith("..")||isAbsolute(inside))return undefined;
 const parts=inside.split(sep).map(part=>part.normalize("NFC")),prefix=DRIVER_WRITERS_POLICY_V1.ticketRoot,length=prefix.length+DRIVER_WRITERS_POLICY_V1.ticketDepth;
 if(parts.length<length||prefix.some((name,index)=>parts[index]!==name))return undefined;
 return parts.slice(0,length).join("/");
};

/** 🔎️ The ticket folders (checkout relative, slashes, sorted) an invocation works in: the folder of the environment variable, of the working directory, of every argument and of every `--option=value`, each tried relative to the working directory and to the checkout; a folder counts only when its ticket manifest exists. */
export function ticketFoldersOfInvocationV1(input:DriverInvocationV1,world:DriverWritersWorldV1={}):readonly string[]{
 const exists=world.exists??existsSync,cwd=input.cwd??process.cwd(),policy=DRIVER_WRITERS_POLICY_V1;
 const candidates=[...policy.environment.map(name=>input.environment[name]??""),cwd,...input.args,...input.args.filter(argument=>argument.startsWith("--")&&argument.includes("=")).map(argument=>argument.slice(argument.indexOf("=")+1))];
 const found=new Set<string>();
 for(const candidate of candidates)for(const base of[cwd,input.root]){
  const folder=folderOf(input.root,base,candidate);
  if(folder!==undefined&&exists(join(input.root,...folder.split("/"),policy.ticketManifest)))found.add(folder);
 }
 return Object.freeze([...found].sort());
}

/** 🏷️ The command of an invocation that has no parsed form: the first argument that is neither the program word nor an option; `undefined` for none. The door passes the command its parser found in `verb`. */
export function driverVerbV1(args:readonly string[]):string|undefined{
 const rest=args[0]!==undefined&&DRIVER_WRITERS_POLICY_V1.skippedFirstArguments.includes(args[0])?args.slice(1):args;
 return rest.find(argument=>!argument.startsWith("-"));
}

/** ✍️ Runs a driver as a live writer of every ticket it works in: a command of the policy registers the process for the ticket folders it names (so the ownership guard of the sweep, the collection and the purge sees a live writer while it runs) and releases them when it ends, normally, by error or by cancellation; a process that is killed leaves a record that the guard ignores because the process is gone. Any other command registers nothing. A registry that cannot be written never stops the driver.
 * @see ../🛡️ticket-output-guard/🟦️.ts
 * @see ./🧪️tests/🟦️.ts */
export async function withDriverWritersV1<T>(input:DriverInvocationV1,run:()=>Promise<T>,world:DriverWritersWorldV1={}):Promise<T>{
 const verb=input.verb??driverVerbV1(input.args);
 if(verb===undefined||!DRIVER_WRITERS_POLICY_V1.verbs.includes(verb))return run();
 const register=world.register??registerTicketWriterV1,purpose=`repo ${verb}`.slice(0,DRIVER_WRITERS_POLICY_V1.maximumPurposeLength),held=ticketFoldersOfInvocationV1(input,world).map(folder=>register(input.root,join(input.root,...folder.split("/")),purpose));
 try{return await run();}finally{for(const writer of held)writer.release();}
}
