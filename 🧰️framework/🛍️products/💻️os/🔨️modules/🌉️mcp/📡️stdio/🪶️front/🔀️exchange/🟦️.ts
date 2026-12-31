/** 🔀️ Turns the running `dev mcp stdio os` launcher into the light front inside the same process: process id, parent and pipes stay, and the input already read travels in a private file. */
import {accessSync,constants,rmSync,writeFileSync} from "node:fs";
import {randomUUID} from "node:crypto";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {fileURLToPath} from "node:url";
import type {Readable} from "node:stream";
import {resumeEarlyMcpInputV1,settleEarlyMcpInputV1} from "../../🚪️gateway/⏳️early/🟦️.ts";
import {takeWarmMcpPreludeV1} from "../../🚪️gateway/🟦️.ts";
import {MCP_FRONT_POLICY_V1,MCP_FRONT_TEXTS_V1} from "../🤝️protocol/🟦️.ts";
import {noticeLanguagesV1} from "../../../../../../../📦️packages/🟦️typescript/⚙️runtime/🗣️language/🟦️.ts";

export type McpFrontExchangePortsV1=Readonly<{env:NodeJS.ProcessEnv;input:Readable;execve?:(file:string,args:readonly string[],env:Record<string,string>)=>unknown}>;

/** 🪞️ Returns only when the launch has to go on as it is: the front is not switched on, it is not the front's, the system has no `execve`, or the call was refused. No input is lost in either case.
 * @see https://nodejs.org/api/process.html#processexecvefile-args-env */
export async function replaceMcpLaunchWithFrontV1(args:readonly string[],scriptUrl:string,ports:McpFrontExchangePortsV1={env:process.env,input:process.stdin,execve:process.execve?.bind(process)}):Promise<void>{
 const{env,input,execve}=ports,policy=MCP_FRONT_POLICY_V1;
 if(env[policy.switch.environment]!==policy.switch.value||!execve||process.platform==="win32"||env[policy.environment]!==undefined||!policy.arguments.every((word,index)=>args[index]===word)||args.includes("--help"))return;
 const front=fileURLToPath(new URL("../🟦️.ts",import.meta.url));
 try{accessSync(process.execPath,constants.X_OK);accessSync(front);}catch{return;}
 const nativeReply=takeWarmMcpPreludeV1(input),bytes=await settleEarlyMcpInputV1(input);
 if(bytes===undefined)return resumeEarlyMcpInputV1(input);
 let file:string|undefined;
 try{
  if(bytes.length||nativeReply){
   const path=join(tmpdir(),`semio-mcp-front-input-${randomUUID()}`);
   writeFileSync(path,Buffer.concat([Buffer.from(JSON.stringify(nativeReply??null)+"\n"),bytes]),{flag:"wx",mode:0o600});
   file=path;
  }
  const environment=Object.fromEntries(Object.entries({...env,...file?{[policy.handover]:file}:{}}).filter((entry):entry is [string,string]=>entry[1]!==undefined));
  execve(process.execPath,[process.execPath,...process.execArgv,front,fileURLToPath(scriptUrl),...args],environment);
 }catch(error){
  for(const language of noticeLanguagesV1(["en","de"] as const,env))process.stderr.write(MCP_FRONT_TEXTS_V1.unexchanged[language].replace("{reason}",error instanceof Error?error.message:String(error))+"\n");
 }
 if(file)rmSync(file,{force:true});
 resumeEarlyMcpInputV1(input);
}
