import {spawnSync} from "node:child_process";
import {createHash} from "node:crypto";
import {mkdirSync,readFileSync,readdirSync,writeFileSync} from "node:fs";
import {freemem,homedir} from "node:os";
import {basename,join,relative,resolve,sep} from "node:path";
import {createRequire} from "node:module";

/** 🩺️ Type checks only the files of a stage against live plus stage, without an overlay: `bun <this> <stage> [<workspace>] [--emergency]`. It first waits while a landing process runs or less than 10 GB is available, one line a minute, and gives up with exit code 3 after 90 minutes; `--emergency` starts at once. Importers of the staged files are not checked; the landing gate still does. */
const emergency=process.argv.includes("--emergency"),[stageArgument,workspaceArgument]=process.argv.slice(2).filter(argument=>argument!=="--emergency");
if(!stageArgument)throw new Error("usage: <stage> [<workspace>] [--emergency]");
const minimumBytes=10*1024**3,limitMilliseconds=90*60_000,waitingSince=Date.now();
/** 🚉️ The running landings by their processes (`repo land …`, not `repo land status`): the landing lock does not show one in every phase. */
const landings=():string[]=>{
 const listed=process.platform==="win32"?spawnSync("powershell",["-NoProfile","-Command","Get-CimInstance Win32_Process | ForEach-Object { \"$($_.ProcessId) - $($_.CommandLine)\" }"],{encoding:"utf8"}):spawnSync("ps",["-axww","-o","pid=,etime=,command="],{encoding:"utf8",env:{...process.env,LC_ALL:"C.UTF-8"}});
 if(listed.status!==0)throw new Error("the process list is not readable; --emergency starts without it");
 return listed.stdout.split("\n").flatMap(line=>{const found=/^\s*(\d+)\s+(\S+)\s+(?:\S*[/\\])?repo(?:\.exe)?"?\s+land\s+(?!status\b)(.*)$/u.exec(line);return found?[`pid ${found[1]} (running ${found[2]}): repo land ${found[3]!.trim().slice(0,120)}`]:[];});
};
let availableBytes:()=>number|undefined=()=>undefined;
if(!emergency){
 const {hostAvailableBytesV1}=await import(join(resolve(workspaceArgument??process.cwd()),"🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📡️sampling/🟦️.ts"));
 availableBytes=hostAvailableBytesV1;
 for(;;){
  const running=landings(),available=availableBytes()??freemem();
  if(running.length===0&&available>=minimumBytes)break;
  const why=running.length?`a landing runs, ${running.join("; ")}`:`${Math.round(available/1048576)} MB available, ${minimumBytes/1048576} MB needed`;
  if(Date.now()-waitingSince>=limitMilliseconds){console.error(`quick check gave up after ${Math.round((Date.now()-waitingSince)/60_000)} min: ${why}`);process.exit(3);}
  console.error(`quick check waits since ${new Date(waitingSince).toLocaleTimeString("de-CH")}: ${why}`);
  await new Promise(done=>setTimeout(done,60_000));
 }
}
const stage=resolve(stageArgument),root=resolve(workspaceArgument??process.cwd()),tree=join(stage,"tree"),started=performance.now();
const ts=createRequire(join(root,"package.json"))("typescript") as typeof import("typescript");
const manifest=JSON.parse(readFileSync(join(stage,"stage.json"),"utf8")) as {deletes:string[]};
const staged=(readdirSync(tree,{recursive:true,withFileTypes:true})).filter(entry=>entry.isFile()).map(entry=>relative(tree,join(entry.parentPath,entry.name)));
const deleted=new Set(manifest.deletes.map(path=>join(root,path))),overlay=new Map(staged.map(path=>[join(root,path),join(tree,path)]));
const added=new Set<string>();for(const path of overlay.keys())for(let folder=path;folder.length>root.length;folder=folder.slice(0,folder.lastIndexOf(sep)))added.add(folder);
const config=ts.getParsedCommandLineOfConfigFile(join(root,"tsconfig.json"),{noEmit:true,skipLibCheck:true,incremental:false,composite:false},{...ts.sys,readDirectory:()=>[],onUnRecoverableConfigFileDiagnostic:diagnostic=>{throw new Error(ts.flattenDiagnosticMessageText(diagnostic.messageText,"\n"));}})!;
const checked=[...overlay.keys()].filter(file=>/\.(?:ts|tsx|mts|cts)$/u.test(file)),sources=new Map<string,import("typescript").SourceFile>();
function check(withStage:boolean,files:readonly string[]){
 const host=ts.createCompilerHost(config.options,true),live={readFile:host.readFile.bind(host),fileExists:host.fileExists.bind(host),directoryExists:host.directoryExists!.bind(host)};
 if(withStage){
  host.readFile=file=>deleted.has(file)?undefined:live.readFile(overlay.get(file)??file);
  host.fileExists=file=>!deleted.has(file)&&(overlay.has(file)||live.fileExists(file));
  host.directoryExists=folder=>added.has(folder)||live.directoryExists(folder);
 }
 host.getSourceFile=(file,version)=>{const key=withStage&&overlay.has(file)?"stage:"+file:file,held=sources.get(key);if(held)return held;const text=host.readFile(file);if(text===undefined)return undefined;const source=ts.createSourceFile(file,text,version,true);sources.set(key,source);return source;};
 const program=ts.createProgram({rootNames:files.filter(file=>host.fileExists(file)),options:config.options,host}),found=[...program.getOptionsDiagnostics(),...program.getGlobalDiagnostics()];
 for(const file of files){const source=program.getSourceFile(file);if(source)found.push(...program.getSyntacticDiagnostics(source),...program.getSemanticDiagnostics(source));}
 return{found,count:program.getSourceFiles().length};
}
const identity=(diagnostic:import("typescript").Diagnostic)=>`${diagnostic.file?.fileName}|${diagnostic.code}|${ts.flattenDiagnosticMessageText(diagnostic.messageText," ")}`;
const staging=check(true,checked),known=new Map<string,number>();
if(staging.found.length)for(const diagnostic of check(false,checked).found)known.set(identity(diagnostic),(known.get(identity(diagnostic))??0)+1);
const introduced=staging.found.filter(diagnostic=>{const key=identity(diagnostic),left=known.get(key)??0;known.set(key,left-1);return left<=0;});
for(const diagnostic of introduced){const at=diagnostic.file&&diagnostic.start!==undefined?diagnostic.file.getLineAndCharacterOfPosition(diagnostic.start):undefined;console.log(`${diagnostic.file?relative(root,diagnostic.file.fileName):"(options)"}${at?`(${at.line+1},${at.character+1})`:""}: TS${diagnostic.code}: ${ts.flattenDiagnosticMessageText(diagnostic.messageText," ").slice(0,300)}`);}
console.log(JSON.stringify({staged:staged.length,checked:checked.length,programFiles:staging.count,errors:introduced.length,alreadyLive:staging.found.length-introduced.length,totalSeconds:+((performance.now()-started)/1000).toFixed(1),rssMegabytes:Math.round(process.memoryUsage().rss/1048576)}));
const digest=createHash("sha256");for(const path of [join(stage,"stage.json"),...staged.sort().map(path=>join(tree,path))])digest.update(path.slice(stage.length)).update("\0").update(readFileSync(path)).update("\0");
const records=join(homedir(),".local/share/semio/quick-check");mkdirSync(records,{recursive:true});writeFileSync(join(records,basename(stage)+".json"),JSON.stringify({stage,sha256:digest.digest("hex"),passed:introduced.length===0,at:new Date().toISOString()}));
process.exitCode=introduced.length?1:0;
