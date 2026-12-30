/** 🔒️ The kernel's own refusal for test processes on macOS: a Bun test process confines itself before any test file is loaded, and every program it starts, a script file too, inherits it. The guard on started commands reads only what a test process starts itself; a script file once registered a test's service in the place of the machine's real one (28 December 2026).
 * @see ../🔣️.json `kernel` @see https://bun.com/docs/runtime/ffi */
import {spawnSync} from "node:child_process";
import policy from "../🔣️.json" with {type:"json"};

/** 🧾️ The whole command line of this process: a preload sees only the first test file in `process.argv`. */
export const commandLineV1=():string=>{const run=spawnSync("/bin/ps",["-ww","-o","args=","-p",String(process.pid)],{encoding:"utf8",timeout:5000,env:{LC_ALL:"en_US.UTF-8"}});return run.status===0?run.stdout.normalize("NFC"):process.argv.join(" ");};
const quoted=(path:string):string=>JSON.stringify(path);
/** 📜️ The profile: everything is allowed except starting `programs`; `ps` is set-uid, which a confined process could not start otherwise. */
export const kernelProfileV1=(programs:readonly string[]=policy.kernel.programs):string=>`(version 1)(allow default)(deny process-exec* ${programs.map(path=>`(literal ${quoted(path)})`).join(" ")})(allow process-exec* (with no-sandbox) (literal "/bin/ps"))`;

/** 🎯️ Whether a process with this command line is confined: not when any of its test files is one that applies its own sandbox or one that an exception lets reach the real service manager. */
export const kernelGuardsV1=(platform:string,line:string,environment:Readonly<Record<string,string|undefined>>):boolean=>platform==="darwin"&&!policy.kernel.sandboxed.some(test=>line.includes(test))&&!policy.exceptions.some(row=>row.environment!==undefined&&line.includes(row.test)&&Object.entries(row.environment).every(([name,value])=>environment[name]===value));

/** 🚫️ Whether every program of the policy is refused to this process already, tried with a call that only reads. */
export const kernelRefusesV1=(programs:readonly string[]=policy.kernel.programs):boolean=>programs.every(program=>["EPERM","EACCES"].includes((spawnSync(program,["version"],{stdio:"ignore",timeout:5000}).error as {code?:string}|undefined)?.code??""));

/** 🔐️ Confines this process for good; answers why it could not, `undefined` when it is confined. A process that inherited a confinement cannot take a profile with an unconfined program again: it is confined when the programs are refused to it already. */
export async function confineProcessV1(programs:readonly string[]=policy.kernel.programs,library="/usr/lib/libsandbox.1.dylib"):Promise<string|undefined>{
 try{
  const {CString,FFIType,dlopen,ptr}=await import("bun:ffi"),{symbols}=dlopen(library,{sandbox_init:{args:[FFIType.ptr,FFIType.u64,FFIType.ptr],returns:FFIType.i32},sandbox_check:{args:[FFIType.i32,FFIType.ptr,FFIType.i32],returns:FFIType.i32}});
  if(symbols.sandbox_check(process.pid,null,0)!==0&&kernelRefusesV1(programs))return undefined;
  const text=Buffer.from(kernelProfileV1(programs)+"\0"),error=new BigUint64Array(1);
  return symbols.sandbox_init(ptr(text),0,ptr(error))===0?undefined:error[0]?new CString(Number(error[0]) as never).toString():"sandbox_init";
 }catch(error){return String((error as Error).message??error);}
}

/** 🚼️ What the test preload calls: confines the process when it is to be guarded and says in both languages when that fails. */
export async function guardServicesByKernelV1(ports:Readonly<{platform?:string;line?:()=>string;environment?:Readonly<Record<string,string|undefined>>;confine?:()=>Promise<string|undefined>;say?:(line:string)=>void}>={}):Promise<"confined"|"exempt"|"missing">{
 const platform=ports.platform??process.platform;
 if(platform!=="darwin"||!kernelGuardsV1(platform,(ports.line??commandLineV1)(),ports.environment??process.env))return "exempt";
 const reason=await (ports.confine??confineProcessV1)();
 if(reason===undefined)return "confined";
 for(const language of ["en","de"] as const)(ports.say??(line=>process.stderr.write(line+"\n")))(policy.kernel.missing[language].replace("{reason}",reason));
 return "missing";
}
