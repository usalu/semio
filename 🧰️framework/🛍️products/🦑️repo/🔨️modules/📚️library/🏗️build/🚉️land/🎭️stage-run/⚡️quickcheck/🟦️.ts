import {createRequire} from "node:module";
import {join,relative,resolve,sep} from "node:path";
import {landChangesetV1,readLandPolicyV1,type LandPolicyV1} from "../../🟦️.ts";
import {refuseStageRunV1,stageRunTextV1} from "../📖️texts/🟦️.ts";
import type {StageRunRequestV1,StageRunResultV1} from "../🟦️.ts";

type Compiler=typeof import("typescript");
type Finding=import("typescript").Diagnostic;

/** 🩺️ One type error the stage introduces: the workspace-relative path (empty for an option error), the one-based position, the compiler code and its first line. */
export type StageTypeFindingV1=Readonly<{path:string;line:number;column:number;code:number;message:string}>;

/** ⚡️ Type checks only the staged files against live plus stage, without an overlay: a compiler host reads the staged bytes over the live tree. Errors the live files already have are left out. Importers are not checked; the landing gate does that. */
export function stageTypeFindingsV1(root:string,staged:ReadonlyMap<string,Uint8Array>,deleted:readonly string[],signal?:AbortSignal):Readonly<{checked:number;findings:readonly StageTypeFindingV1[]}>{
 const ts=createRequire(import.meta.url)("typescript") as Compiler,base=resolve(root),decoder=new TextDecoder();
 const written=new Map([...staged].map(([path,bytes])=>[join(base,path),decoder.decode(bytes)])),removed=new Set(deleted.map(path=>join(base,path)));
 const checked=[...written.keys()].filter(file=>/\.(?:ts|tsx|mts|cts)$/u.test(file));
 if(!checked.length)return {checked:0,findings:[]};
 const folders=new Set<string>();for(const file of written.keys())for(let folder=file.slice(0,file.lastIndexOf(sep));folder.length>base.length;folder=folder.slice(0,folder.lastIndexOf(sep)))folders.add(folder);
 const config=ts.getParsedCommandLineOfConfigFile(join(base,"tsconfig.json"),{noEmit:true,skipLibCheck:true,incremental:false,composite:false},{...ts.sys,readDirectory:()=>[],onUnRecoverableConfigFileDiagnostic:()=>{}});
 if(config===undefined)throw refuseStageRunV1("missing","quickcheck.config",{file:join(base,"tsconfig.json")});
 const sources=new Map<string,import("typescript").SourceFile>(),stop=():void=>{if(signal?.aborted)throw refuseStageRunV1("cancelled","cancelled");};
 const check=(withStage:boolean):Finding[]=>{
  stop();
  const host=ts.createCompilerHost(config.options,true),live={readFile:host.readFile.bind(host),fileExists:host.fileExists.bind(host),directoryExists:host.directoryExists!.bind(host)};
  if(withStage){
   host.readFile=file=>removed.has(file)?undefined:written.get(file)??live.readFile(file);
   host.fileExists=file=>!removed.has(file)&&(written.has(file)||live.fileExists(file));
   host.directoryExists=folder=>folders.has(folder)||live.directoryExists(folder);
  }
  host.getSourceFile=(file,version)=>{
   const key=withStage&&written.has(file)?"stage:"+file:file,held=sources.get(key);if(held)return held;
   const text=host.readFile(file);if(text===undefined)return undefined;
   const source=ts.createSourceFile(file,text,version,true);sources.set(key,source);return source;
  };
  const program=ts.createProgram({rootNames:checked.filter(file=>host.fileExists(file)),options:config.options,host}),found:Finding[]=[...program.getOptionsDiagnostics(),...program.getGlobalDiagnostics()];
  for(const file of checked){stop();const source=program.getSourceFile(file);if(source)found.push(...program.getSyntacticDiagnostics(source),...program.getSemanticDiagnostics(source));}
  return found;
 };
 const identity=(finding:Finding):string=>`${finding.file?.fileName}|${finding.code}|${ts.flattenDiagnosticMessageText(finding.messageText," ")}`;
 const staging=check(true),known=new Map<string,number>();
 if(staging.length)for(const finding of check(false))known.set(identity(finding),(known.get(identity(finding))??0)+1);
 const findings=staging.filter(finding=>{const key=identity(finding),left=known.get(key)??0;known.set(key,left-1);return left<=0;}).map(finding=>{
  const at=finding.file&&finding.start!==undefined?finding.file.getLineAndCharacterOfPosition(finding.start):undefined;
  return {path:finding.file?relative(base,finding.file.fileName).split(sep).join("/"):"",line:at?at.line+1:0,column:at?at.character+1:0,code:finding.code,message:ts.flattenDiagnosticMessageText(finding.messageText," ").slice(0,400)};
 });
 return {checked:checked.length,findings};
}

/** 🚦️ `repo stage quickcheck <stage>`: the verdict on the staged files alone, meant to run before a stage is queued for landing. */
export async function stageQuickCheckV1(request:StageRunRequestV1,ports:Readonly<{policy?:LandPolicyV1;now?:()=>number}>={}):Promise<StageRunResultV1>{
 const now=ports.now??Date.now,begin=now(),changeset=landChangesetV1(resolve(request.directory),ports.policy??readLandPolicyV1());
 request.notice?.(stageRunTextV1(request.language,"progress.quickcheck",{count:changeset.bytes.size}));
 const {checked,findings}=stageTypeFindingsV1(request.root,changeset.bytes,changeset.entries.filter(entry=>entry.op!=="write").map(entry=>entry.path),request.signal);
 const summary=!checked?stageRunTextV1(request.language,"quickcheck.nothing"):findings.length?stageRunTextV1(request.language,"quickcheck.failed",{files:checked,errors:findings.length}):stageRunTextV1(request.language,"quickcheck.clean",{files:checked});
 return {version:1,command:"quickcheck",stage:request.directory,overlay:"",status:findings.length?"failed":"passed",seconds:Math.round((now()-begin)/100)/10,lines:[...findings.map(finding=>`${finding.path}(${finding.line},${finding.column}): TS${finding.code}: ${finding.message}`),summary]};
}
