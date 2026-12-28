import contract from"./🔣️.json"with{type:"json"};
import{sourceClosureNodeModuleTextV1}from"../🟨️.mjs";
import{SOURCE_CLOSURE_JSX_COMPILER_POLICY_V1,sourceClosureNodeReadCompilerImageV1,sourceClosureNodeCompilerMarkerV1,sourceClosureNodeAdmitCompilerV1,sourceClosureNodeJsxTextV1}from"../🟨️jsx.mjs";
import * as fs from "node:fs";
import {createHash} from "node:crypto";
import{runtimeExecutableForV1}from"../../../../../../../../../📦️packages/🟦️typescript/⚙️runtime/🏷️identity/🟦️.ts";
import{spawn}from"node:child_process";
import{join}from"node:path";
import{pathToFileURL}from"node:url";

/** 🗣️ A language the strict parse speaks. */
export type StrictParseLanguageV1=keyof typeof contract.texts.refused;
/** 🧾️ One file the sealed Node loader cannot compile: the line V8 or the type stripper named (0 when none) and why, in the selected languages. */
export type StrictParseRowV1=Readonly<{path:string;line:number;column:number;message:string}>;
/** ⚖️ The verdict over a set of files: the refused files, or `failure` when the check itself did not run, so nothing was proven. */
export type StrictParseResultV1=Readonly<{rows:readonly StrictParseRowV1[];failure?:StrictParseRowV1}>;
/** 🎛️ The selected languages, cancellation, progress (files compiled of all) and, for tests, another executable than the registered Node runtime. */
export type StrictParseOptionsV1=Readonly<{languages:readonly StrictParseLanguageV1[];signal?:AbortSignal;progress?:(done:number,total:number)=>void;executable?:string;compilerRoot?:string;compilerMarker?:string}>;

/** 🔏️ The exact installed JSX compiler identity, used by parse proofs and captured execution. */
export function strictParseCompilerMarkerV1(root:string):string{
 const image=sourceClosureNodeReadCompilerImageV1(root,fs,join,SOURCE_CLOSURE_JSX_COMPILER_POLICY_V1);
 return sourceClosureNodeCompilerMarkerV1(JSON.parse(image.manifest).version,image.bytes);
}

/** 🧾️ Proofs include the compiler image, transform program and Node runtime identity. */
export function strictParseProofIdentityV1(marker:string):string{
 return createHash("sha256").update(marker).update("\0").update(sourceClosureNodeModuleTextV1.toString()).update("\0").update(sourceClosureNodeJsxTextV1.toString()).update("\0").update(runtimeExecutableForV1(contract.runtime as Parameters<typeof runtimeExecutableForV1>[0])).digest("hex");
}

/** 🔬️ The program of the check child: reads `{files:[{path,url,text}],maximumRows,progressEvery}` from stdin, makes the module text of each file with the loader's own {@link sourceClosureNodeModuleTextV1} and compiles it as a V8 `SourceTextModule`, never linked nor evaluated; writes one JSON line per refused file, a `{done}` line after every `progressEvery` files and a last `{end}` line.
 * @see ../🟨️.mjs the loader that embeds the same function */
export const strictParseProgramV1=String.raw`const{stripTypeScriptTypes}=await import("node:module"),{SourceTextModule,runInThisContext}=await import("node:vm"),{createHash}=await import("node:crypto"),{join,dirname}=await import("node:path"),fs=await import("node:fs"),chunks=[];for await(const chunk of process.stdin)chunks.push(chunk);const{files,maximumRows,progressEvery,compilerRoot,compilerMarker}=JSON.parse(Buffer.concat(chunks).toString("utf8")),moduleText=${sourceClosureNodeModuleTextV1.toString()},jsx=${sourceClosureNodeJsxTextV1.toString()};let compiler;if(compilerMarker)try{const image=(${sourceClosureNodeReadCompilerImageV1.toString()})(compilerRoot,fs,join,${JSON.stringify(SOURCE_CLOSURE_JSX_COMPILER_POLICY_V1)});compiler=(${sourceClosureNodeAdmitCompilerV1.toString()})({...image,marker:compilerMarker},{createHash,runInThisContext,getBuiltinModule:process.getBuiltinModule,dirname});}catch(error){console.error(String(error?.message??error));process.exit(1);}let done=0,refused=0;for(const file of files){try{new SourceTextModule(moduleText(file.path,file.text,file.url,stripTypeScriptTypes,jsx,compiler),{identifier:file.url});}catch(error){const head=String(error?.stack??"").split("\n")[0];if(refused++<maximumRows)process.stdout.write(JSON.stringify({path:file.path,line:head.startsWith(file.url+":")?Number(head.slice(file.url.length+1))||0:0,message:String(error?.message??error)})+"\n");}if(++done%progressEvery===0&&done<files.length)process.stdout.write(JSON.stringify({done})+"\n");}process.stdout.write(JSON.stringify({end:done})+"\n");`;

/** 📈️ The progress line of a long check (the first promotion of a tree compiles every file) in the selected languages. */
export const strictParseProgressTextV1=(languages:readonly StrictParseLanguageV1[],done:number,total:number):string=>languages.map(language=>contract.texts.progress[language].replace("{done}",String(done)).replace("{total}",String(total))).join(" / ");

/** 🛡️ Admits a file into a sealed tree only when the sealed Node loader can compile it: every code file is stripped and compiled exactly as the loader does it, in one Node child, so a module V8 rejects (a repeated import binding, which bun's transpiler silently drops) is refused here instead of breaking the sealed install. Answers the refused files, or a `failure` when the check did not run (no Node, timeout, crash); rejects with the reason of `signal` when cancelled.
 * @param root the absolute root the paths are relative to, as the loader resolves them
 * @param files the files to check; only the code extensions of the contract are compiled
 * @see ./🧪️tests/🟦️.ts the vectors and the independent oracle */
export function strictParseRowsV1(root:string,files:readonly Readonly<{path:string;bytes:()=>Buffer}>[],options:StrictParseOptionsV1):Promise<StrictParseResultV1>{
 const code=files.filter(file=>contract.extensions.some(extension=>file.path.endsWith(extension)));
 if(code.length===0)return Promise.resolve(Object.freeze({rows:[]}));
 options.signal?.throwIfAborted();
 const say=(key:keyof typeof contract.texts,values:Readonly<Record<string,string>>)=>options.languages.map(language=>contract.texts[key][language].replace(/\{(\w+)\}/gu,(_,name:string)=>values[name]!)).join("\n");
 const failure=(reason:string):StrictParseResultV1=>Object.freeze({rows:[],failure:{path:"(strict-parse)",line:0,column:0,message:say("unavailable",{reason:reason.trim().split("\n")[0]!.slice(0,200)||"-"})}});
 let compilerMarker:string|undefined;const compilerRoot=options.compilerRoot??process.cwd();
 if(code.some(file=>/\.[cm]?[jt]sx$/u.test(file.path)))try{compilerMarker=options.compilerMarker??strictParseCompilerMarkerV1(compilerRoot);}catch(error){return Promise.resolve(failure(String(error)));}
 return new Promise((accept,reject)=>{
  const child=spawn(options.executable??runtimeExecutableForV1(contract.runtime as Parameters<typeof runtimeExecutableForV1>[0]),[...contract.arguments,strictParseProgramV1],{stdio:["pipe","pipe","pipe"],windowsHide:true});
  const rows:StrictParseRowV1[]=[];let pending="",bytes=0,err="",done=0,settled=false;
  const finish=(result:StrictParseResultV1|Error)=>{if(settled)return;settled=true;clearTimeout(timer);options.signal?.removeEventListener("abort",stop);if(result instanceof Error)reject(result);else accept(result);};
  const stop=()=>{child.kill("SIGKILL");finish(options.signal!.reason instanceof Error?options.signal!.reason:Error(String(options.signal!.reason)));};
  const timer=setTimeout(()=>{child.kill("SIGKILL");finish(failure("timeout "+contract.timeoutMilliseconds+" ms"));},contract.timeoutMilliseconds);
  options.signal?.addEventListener("abort",stop,{once:true});
  const line=(text:string)=>{if(!text)return;const value=JSON.parse(text) as{path?:string;line?:number;message?:string;done?:number;end?:number};if(value.end!==undefined){done=value.end;return;}if(value.done!==undefined){options.progress?.(value.done,code.length);return;}rows.push(Object.freeze({path:value.path!,line:value.line!,column:0,message:say("refused",{message:value.message!})}));};
  child.stdout.on("data",(chunk:Buffer)=>{bytes+=chunk.length;if(bytes>contract.maximumOutputBytes){child.kill("SIGKILL");finish(failure("output over "+contract.maximumOutputBytes+" bytes"));return;}const parts=(pending+chunk.toString("utf8")).split("\n");pending=parts.pop()!;try{parts.forEach(line);}catch(error){child.kill("SIGKILL");finish(failure(String(error)));}});
  child.stderr.on("data",(chunk:Buffer)=>{if(err.length<4096)err+=chunk.toString("utf8");});
  child.once("error",error=>finish(failure(error.message)));
  child.once("close",(status,signal)=>finish(status===0&&pending===""&&done===code.length?Object.freeze({rows:Object.freeze(rows)}):failure(err||"exit "+(status??signal))));
  child.stdin.on("error",()=>{});
  child.stdin.end(JSON.stringify({maximumRows:contract.maximumRows,progressEvery:contract.progressEvery,compilerRoot,compilerMarker,files:code.map(file=>({path:file.path,url:pathToFileURL(join(root,...file.path.split("/"))).href,text:file.bytes().toString("utf8")}))}));
 });
}
