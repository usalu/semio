import {noticeLanguagesV1} from "../../../../📦️packages/🟦️typescript/⚙️runtime/🗣️language/🟦️.ts";
import{spawnSync}from"node:child_process";
import{chmodSync,lstatSync,readFileSync,readdirSync}from"node:fs";
import{dirname,join,posix,resolve,sep,win32}from"node:path";
import protocol from"./🔣️.json"with{type:"json"};
import{pinnedTestToolVariableV1,pinnedTestToolsV1}from"./📌️pinned/🟦️.ts";
import{describeTestPythonV1,resolveTestPythonV1}from"./🐍️environment/🟦️.ts";
import{toolRootV1}from"../../🧰️tools/🔎️resolve/🟦️.ts";
import { runtimeWhichV1 } from "../../../../📦️packages/🟦️typescript/⚙️runtime/🚀️process/🟦️.ts";

type CandidateV1=Readonly<{command:string;arguments?:readonly string[];platforms?:readonly string[]}>;
type ToolRowV1=Readonly<{candidates:readonly CandidateV1[];probe:readonly string[];pattern:string;locate?:readonly string[]}>;
/** 🧰️ Names a tool the test suites may need from the host: an interpreter or a search program that is not part of every machine. */
export type TestToolNameV1=keyof typeof protocol.tools;
/** 🔌️ What resolving a tool touches, replaceable so every host is testable on any host. */
export type TestToolchainPortV1=Readonly<{platform:NodeJS.Platform;which(command:string):string|null;run(command:string,args:readonly string[]):Readonly<{status:number|null;stdout:string}>;environment:Readonly<Record<string,string|undefined>>;write(text:string):void}>;
/** 🛠️ The outcome: an absolute program path, or null with the candidates that were tried. */
export type TestToolResolutionV1=Readonly<{tool:TestToolNameV1;path:string|null;tried:readonly string[]}>;

const systemPort:TestToolchainPortV1=Object.freeze({platform:process.platform,which:command=>runtimeWhichV1(command),run:(command,args)=>{const result=spawnSync(command,[...args],{encoding:"utf8",timeout:protocol.binding.probeTimeoutMilliseconds,windowsHide:true});return{status:result.status,stdout:(result.stdout??"")+(result.stderr??"")};},environment:process.env,write:text=>{process.stderr.write(text+"\n");}});

const pinnedProgramV1=(tool:TestToolNameV1,environment:Readonly<Record<string,string|undefined>>):string|undefined=>{
 try{return pinnedTestToolsV1([tool],undefined,environment)[pinnedTestToolVariableV1(tool)];}catch{return undefined;}
};

/** 🔎️ Resolves one tool: the program the runner binds (`SEMIO_TEST_<TOOL>_BINARY`), else on the system port the managed program the tool registry provisions for this checkout (the locked repo-managed one, no PATH lookup, so a slow or stubbed interpreter shim of the machine is never probed), else, only where the registry does not provide it, the first declared candidate that exists on PATH and answers its probe like the wanted program (a Windows Store stub or a Python 2 answers differently and is skipped); a launcher such as `py -3` is turned into the interpreter it starts, so the answer is always one program path. */
export function resolveTestToolV1(tool:TestToolNameV1,port:TestToolchainPortV1=systemPort):TestToolResolutionV1{
 const row=protocol.tools[tool] as ToolRowV1,tried:string[]=[];
 const variable=pinnedTestToolVariableV1(tool),bound=port.environment[variable];
 if(bound===undefined&&port===systemPort){
  const managed=pinnedProgramV1(tool,port.environment);
  if(managed!==undefined){
   tried.push(variable);
   const probe=port.run(managed,row.probe);
   if(probe.status===0&&new RegExp(row.pattern,"u").test(probe.stdout.trim()))return Object.freeze({tool,path:managed,tried});
  }
 }
 if(bound!==undefined){
  tried.push(variable);
  const absolute=port.platform==="win32"?win32.isAbsolute(bound)&&win32.parse(bound).root.length>1:posix.isAbsolute(bound);
  if(!absolute||bound.length>protocol.binding.maximumPathUnits||bound.includes("\0"))return Object.freeze({tool,path:null,tried});
  const probe=port.run(bound,row.probe);
  return Object.freeze({tool,path:probe.status===0&&new RegExp(row.pattern,"u").test(probe.stdout.trim())?bound:null,tried});
 }
 for(const candidate of row.candidates){
  if(candidate.platforms&&!candidate.platforms.includes(port.platform))continue;
  const extra=candidate.arguments??[];tried.push([candidate.command,...extra].join(" "));
  const found=port.which(candidate.command);if(found===null)continue;
  const probe=port.run(found,[...extra,...row.probe]);
  if(probe.status!==0||!new RegExp(row.pattern,"u").test(probe.stdout.trim()))continue;
  if(extra.length&&row.locate){const located=port.run(found,[...extra,...row.locate]),path=located.stdout.trim();if(located.status===0&&path)return Object.freeze({tool,path,tried});continue;}
  return Object.freeze({tool,path:found,tried});
 }
 return Object.freeze({tool,path:null,tried});
}

/** 🗣️ Renders the missing-tool message in the language the language protocol chooses, one line per declared language when it chooses none. */
export function describeMissingTestToolV1(resolution:TestToolResolutionV1,environment:Readonly<Record<string,string|undefined>>=process.env):string{
 return noticeLanguagesV1(protocol.languages as readonly ("en"|"de")[],environment).map(language=>protocol.messages.missing[language].replaceAll("{tool}",resolution.tool).replaceAll("{tried}",resolution.tried.join(", "))).join("\n");
}

const resolved=new Map<TestToolNameV1,TestToolResolutionV1>();
let pythonOutcome:ReturnType<typeof resolveTestPythonV1>|undefined;
const pythonEnvironmentV1=(port:TestToolchainPortV1)=>pythonOutcome??=resolveTestPythonV1(toolRootV1(import.meta.dirname),port.environment);
const testPythonEnvironmentV1=(port:TestToolchainPortV1):string|null=>{const outcome=pythonEnvironmentV1(port);if(outcome.path===null){port.write(describeTestPythonV1(outcome,port.environment));pythonOutcome=undefined;}return outcome.path;};
const requireTestPythonEnvironmentV1=(port:TestToolchainPortV1):string=>{const outcome=pythonEnvironmentV1(port);if(outcome.path===null){pythonOutcome=undefined;throw Error(describeTestPythonV1(outcome,port.environment));}return outcome.path;};
/** 🔧️ Returns the program path of a test tool or null, resolving once per process; a missing tool is announced once with the reason, so a skipped comparison is never silent. */
export function testToolPathV1(tool:TestToolNameV1,port:TestToolchainPortV1=systemPort):string|null{
 if(tool==="python"&&port===systemPort)return testPythonEnvironmentV1(port);
 const cached=port===systemPort?resolved.get(tool):undefined;if(cached)return cached.path;
 const resolution=resolveTestToolV1(tool,port);
 if(port===systemPort)resolved.set(tool,resolution);
 if(resolution.path===null)port.write(describeMissingTestToolV1(resolution,port.environment));
 return resolution.path;
}
/** 📌️ Requires the probed binding of the pinned tool without consulting host PATH: the canonical runner's explicit binding, else on the system port the tool the registry provisions for this checkout (the locked repo-managed one), refused loudly when it is not provisioned. */
export function requirePinnedTestToolV1(tool:TestToolNameV1,port:TestToolchainPortV1=systemPort):string{
 if(tool==="python"&&port===systemPort)return requireTestPythonEnvironmentV1(port);
 const binding=pinnedTestToolVariableV1(tool);
 if(port===systemPort&&port.environment[binding]===undefined)port={...port,environment:{...port.environment,...pinnedTestToolsV1([tool],undefined,port.environment)}};
 const missing=()=>Error(noticeLanguagesV1(protocol.languages as readonly ("en"|"de")[],port.environment).map(language=>protocol.messages.bindingRequired[language].replaceAll("{tool}",tool).replaceAll("{binding}",binding)).join("\n"));
 if(port.environment[binding]===undefined)throw missing();const result=resolveTestToolV1(tool,port);if(result.path===null)throw missing();return result.path;
}
/** 🐍️ The Python for independent oracles: the one interpreter of the locked environment the repository provisions (`repo dependencies sync --all`), probed for the pinned packages (`jsonschema` …), never one found on the `PATH`; `null` with the reason announced in both languages when this machine does not have it. */
export const testPythonV1=():string|null=>testToolPathV1("python");
/** 🧪️ The ripgrep program for scan oracles, or null. */
export const testRipgrepV1=():string|null=>testToolPathV1("ripgrep");
/** 🚧️ Returns the tool path or throws the bilingual message, for a test that must not pass without it. */
export function requireTestToolV1(tool:TestToolNameV1,port:TestToolchainPortV1=systemPort):string{
 if(tool==="python"&&port===systemPort)return requireTestPythonEnvironmentV1(port);
 const cached=port===systemPort?resolved.get(tool):undefined,resolution=cached??resolveTestToolV1(tool,port);
 if(port===systemPort&&cached===undefined)resolved.set(tool,resolution);
 if(resolution.path===null)throw Error(describeMissingTestToolV1(resolution,port.environment));return resolution.path;
}

const importPattern=/(?:from|import)\s*\(?\s*["'](\.{1,2}\/[^"']+\.ts)["']/gu;
const readSource=(path:string):string|null=>{try{return readFileSync(path,"utf8");}catch{return null;}};
/** 🔭️ Names the tools a source text asks for by the hints the protocol declares for each tool. */
export function testToolsUsedByV1(text:string):readonly TestToolNameV1[]{
 const hints=protocol.usage.hints as Readonly<Record<TestToolNameV1,readonly string[]>>;
 return(Object.keys(hints) as TestToolNameV1[]).filter(tool=>hints[tool].some(hint=>text.includes(hint)));
}
/** 🧲️ Names the tools the given test files need: what each file asks for plus what the test helpers it imports ask for (relative imports into the protocol's closure directory, bounded), so a suite never has to declare by hand a tool its sources already name. A file that cannot be read asks for nothing. */
export function testToolsUsedByFilesV1(files:readonly string[],read:(path:string)=>string|null=readSource):readonly TestToolNameV1[]{
 const found=new Set<TestToolNameV1>(),seen=new Set<string>(),queue=files.map(file=>resolve(file)),inside=sep+protocol.usage.closure.directory+sep;
 for(let path=queue.pop();path!==undefined;path=queue.pop()){
  if(seen.has(path)||seen.size>=protocol.usage.closure.maximumFiles)continue;
  seen.add(path);const text=read(path);if(text===null)continue;
  for(const tool of testToolsUsedByV1(text))found.add(tool);
  for(const match of text.matchAll(importPattern)){const next=resolve(dirname(path),match[1]!);if(next.includes(inside)&&!seen.has(next))queue.push(next);}
 }
 return[...found].sort();
}

const errorCode=(error:unknown)=>(error as NodeJS.ErrnoException)?.code;
/** 🔓️ Makes a tree writable for its owner without any external program (`chmod -R u+w` does not exist on Windows): links are skipped, a vanished entry is ignored, any other failure is thrown. */
export function makeTestTreeWritableV1(directory:string):void{
 const stack=[directory];
 for(let path=stack.pop();path!==undefined;path=stack.pop()){
  let row;try{row=lstatSync(path);}catch(error){if(errorCode(error)==="ENOENT")continue;throw error;}
  if(row.isSymbolicLink())continue;
  try{chmodSync(path,row.mode|0o200);}catch(error){if(errorCode(error)!=="ENOENT")throw error;}
  if(row.isDirectory())for(const name of readdirSync(path))stack.push(join(path,name));
 }
}
