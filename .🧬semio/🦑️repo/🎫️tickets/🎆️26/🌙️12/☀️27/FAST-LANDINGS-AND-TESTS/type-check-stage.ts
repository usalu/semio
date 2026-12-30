/** 🩻️ Type check of stages without an overlay: the stage files lie over the checkout in memory; nothing is written.
 *
 * usage: node type-check-stage.ts [--landed] [--moved-bases] [--beneath <folder>]... [--absent <file>]... [--no-importers] [--json <file>] <stage>...
 *
 * <stage> is a stage folder or its name below ~/.local/share/semio, given in landing order. --beneath lays a folder of older bytes over the live checkout
 * (a `<stage>-rollback-<date>` folder) to see live as it was; --absent hides the paths listed one per line.
 * --landed checks stages that are live already against the text before them: the newest `<stage>-rollback-<date>` folder of each lies beneath, and what the landing added is absent there.
 * Exit 5 before the line when a stage was built on another text than live or the stages before it leave (two stages with the same file in the wrong order, or a base that moved); --moved-bases checks all the same.
 * Exit 4 when nothing was checked (every stage is live already, or holds no script and nothing imports it): that is no pass.
 * Exit 1 for any error in a changed file, old or new (the gate judges every changed file), and for a new one in an importer; 3 when live moved.
 * It holds what `type-check-stage-guard.ts` asks by itself, so no caller has to: it waits out a quiet hub, runs one at a time on the machine, niced, and starts itself
 * again under `repo capacity run`, booked by the last peak of the same stages, else by size: 3584 MB, 5120 above 30 scripts, 7168 above 100, when it has no such grant.
 * Checked: the changed scripts, and every direct relative importer of a changed file in the scan roots of `repo typecheck`, without its limit of 400.
 * Not done, unlike `repo typecheck`: generated inputs are not refreshed first.
 */
import {createHash} from "node:crypto";
import {existsSync,readdirSync,readFileSync,statSync,writeFileSync} from "node:fs";
import {createRequire} from "node:module";
import {homedir,tmpdir} from "node:os";
import {dirname,isAbsolute,join,relative,resolve} from "node:path";
import {fileURLToPath} from "node:url";
import {enterTypeCheckV1,keepPeakV1,TYPE_CHECK_PEAKS_V1} from "./type-check-stage-guard.ts";

const here=dirname(fileURLToPath(import.meta.url)),root=here.slice(0,here.indexOf("/.🧬semio/"));
/** 🚫️ Says that nothing was checked and ends with 4: that is no pass. */
function nothingChecked(live:boolean):never{
 console.log(live?"NOTHING CHECKED, this is no pass: every path of the stage(s) is on live already. To check a landing against the text before it: --landed":"NOTHING CHECKED, this is no pass: the stage(s) change no script, and no script imports what they change.");
 console.log(live?"NICHTS GEPRÜFT, das ist nicht bestanden: Jeder Pfad ist schon live. Eine Landung gegen den Text davor prüfen: --landed":"NICHTS GEPRÜFT, das ist nicht bestanden: Kein Skript geändert, und kein Skript importiert das Geänderte.");
 process.exit(4);
}
/** ⏩️ Whether every path of the named stages is what live holds, asked before the line: that answer needs no waiting. A call with options that change what lies beneath is not judged here. */
function allLive(words:readonly string[]):boolean{
 if(words.some(word=>word.startsWith("--")&&word!=="--no-importers"&&word!=="--moved-bases"))return false;
 const names=words.filter(word=>!word.startsWith("--")).map(word=>isAbsolute(word)||existsSync(join(word,"stage.json"))?resolve(word):join(homedir(),".local/share/semio",word));
 return names.length>0&&names.every(stage=>{const document=JSON.parse(readFileSync(join(stage,"stage.json"),"utf8")),gone:string[]=document.deletes??[];return Object.keys(document.bases).every(path=>gone.includes(path)?!existsSync(join(root,path)):existsSync(join(root,path))&&readFileSync(join(root,path)).equals(readFileSync(join(stage,"tree",path))));});
}
/** 🧱️ The paths of a stage whose base is neither live nor what the stages before it in the call leave: its text would cover theirs, so the check would judge something that never lands. */
function wrongBases(words:readonly string[]):readonly string[]{
 if(words.some(word=>word==="--landed"||word==="--beneath"||word==="--absent"||word==="--moved-bases"))return [];
 const names=words.filter((word,at)=>!word.startsWith("--")&&words[at-1]!=="--json").map(word=>isAbsolute(word)||existsSync(join(word,"stage.json"))?resolve(word):join(homedir(),".local/share/semio",word)),held=new Map<string,Readonly<{hash:string|null;by:string}>>(),wrong:string[]=[];
 const hashOf=(file:string):string|null=>existsSync(file)?createHash("sha256").update(readFileSync(file)).digest("hex"):null;
 for(const stage of names){
  const document=JSON.parse(readFileSync(join(stage,"stage.json"),"utf8")),gone:string[]=document.deletes??[],name=stage.split("/").pop()!;
  for(const [path,base] of Object.entries(document.bases as Record<string,string|null>)){
   const below=held.get(path)??{hash:hashOf(join(root,path)),by:"live"},own=gone.includes(path)?null:hashOf(join(stage,"tree",path));
   if(below.hash!==base&&below.hash!==own)wrong.push(`${name} | ${path} | ${below.by}`);
   held.set(path,{hash:own,by:name});
  }
 }
 return wrong;
}
if(allLive(process.argv.slice(2)))nothingChecked(true);
{
 const wrong=wrongBases(process.argv.slice(2));
 if(wrong.length){
  console.log(`STOPPED before the check: ${wrong.length} path(s) were built on another text than the one below them (stage | path | what lies below). Merge first, or give the stages in landing order; --moved-bases checks all the same.`);
  console.log(`ANGEHALTEN vor der Prüfung: ${wrong.length} Pfad(e) beruhen auf einem anderen Text als dem darunter (Stufe | Pfad | was darunter liegt). Erst zusammenführen oder die Stufen in Lande-Reihenfolge nennen; --moved-bases prüft trotzdem.`);
  for(const line of wrong)console.log("  "+line);
  process.exit(5);
 }
}
/** 🔑️ The keys that one object of a staged JSON file names twice: parsers keep the last one silently. */
function repeatedKeys(words:readonly string[]):readonly string[]{
 const names=words.filter((word,at)=>!word.startsWith("--")&&!["--json","--beneath","--absent"].includes(words[at-1]??"")).map(word=>isAbsolute(word)||existsSync(join(word,"stage.json"))?resolve(word):join(homedir(),".local/share/semio",word)),out:string[]=[];
 for(const stage of names)for(const path of Object.keys(JSON.parse(readFileSync(join(stage,"stage.json"),"utf8")).bases).filter(path=>path.endsWith(".json")&&existsSync(join(stage,"tree",path)))){
  const text=readFileSync(join(stage,"tree",path),"utf8"),open:(Map<string,number>|null)[]=[],tokens=[...text.matchAll(/"(?:[^"\\]|\\.)*"|[{}[\]:\n]/gu)].map(match=>match[0]);let line=1;
  try{JSON.parse(text);}catch{continue;}
  for(const [at,token] of tokens.entries()){
   if(token==="\n")line++;else if(token==="{")open.push(new Map());else if(token==="[")open.push(null);else if(token==="}"||token==="]")open.pop();
   else if(token.startsWith('"')&&tokens.slice(at+1,at+50).find(next=>next!=="\n")===":"){const seen=open.at(-1)!,key=JSON.parse(token) as string;if(seen.has(key))out.push(`${stage.split("/").pop()} | ${path} | ${key} | ${seen.get(key)}, ${line}`);else seen.set(key,line);}
  }
 }
 return out;
}
{
 const twice=repeatedKeys(process.argv.slice(2));
 if(twice.length){
  console.log(`STOPPED before the check: a JSON file names a key twice in one object, and only the last one counts (stage | path | key | lines). Take one out. / ANGEHALTEN vor der Prüfung: Eine JSON-Datei nennt einen Schlüssel zweimal in einem Objekt, nur der letzte gilt (Stufe | Pfad | Schlüssel | Zeilen). Einen entfernen.`);
  for(const line of twice)console.log("  "+line);
  process.exit(6);
 }
}
if(process.argv.slice(2).some(word=>!word.startsWith("--")))await enterTypeCheckV1(fileURLToPath(import.meta.url),process.argv.slice(2),root);
const library=join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build");
const rules=await import(join(library,"🔬️typecheck/🟦️.ts")),{declarationDriftV1}=await import(join(library,"🔬️typecheck/🧾️declarations/🟦️.ts"));
const ts=createRequire(join(root,"package.json"))("typescript");
const policy=rules.readTypecheckPolicyV1();

const options={beneath:[] as string[],absent:[] as string[],importers:true,landed:false,json:"",stages:[] as string[]};
for(let at=2;at<process.argv.length;at++){
 const argument=process.argv[at]!;
 if(argument==="--beneath")options.beneath.push(resolve(process.argv[++at]!));
 else if(argument==="--absent")options.absent.push(...readFileSync(process.argv[++at]!,"utf8").split("\n").filter(Boolean));
 else if(argument==="--landed")options.landed=true;
 else if(argument==="--moved-bases"){}
 else if(argument==="--no-importers")options.importers=false;
 else if(argument==="--json")options.json=resolve(process.argv[++at]!);
 else options.stages.push(isAbsolute(argument)||existsSync(join(argument,"stage.json"))?resolve(argument):join(homedir(),".local/share/semio",argument));
}
if(!options.stages.length){console.error("usage: node type-check-stage.ts [--landed] [--moved-bases] [--beneath <folder>]... [--absent <file>]... [--no-importers] [--json <file>] <stage>...");process.exit(2);}

const started=Date.now(),clock=()=>((Date.now()-started)/1000).toFixed(0)+" s",say=(line:string)=>console.log(`[${clock()}] ${line}`);
const key=(path:string):string=>path.normalize("NFC"),sha=(text:string|Buffer):string=>createHash("sha256").update(text).digest("hex");
const filesBelow=(folder:string):string[]=>readdirSync(folder,{recursive:true,encoding:"utf8"}).filter(path=>statSync(join(folder,path)).isFile());

/** 🧱️ What lies beneath the stages: the checkout, or the older bytes and absences asked for. */
const beneath=new Map<string,string|null>();
if(options.landed)for(const stage of options.stages){
 const name=stage.split("/").pop()!,folder=dirname(stage),back=readdirSync(folder).filter(entry=>entry.startsWith(name+"-rollback-")&&existsSync(join(folder,entry,"rollback.json"))).sort((left,right)=>statSync(join(folder,left)).mtimeMs-statSync(join(folder,right)).mtimeMs).at(-1);
 if(back===undefined){console.log(`NOTHING CHECKED: ${name} has no rollback folder, so the text before it is not known. / NICHTS GEPRÜFT: ${name} hat keinen Rücksetz-Ordner, der Text davor ist unbekannt.`);process.exit(4);}
 for(const path of filesBelow(join(folder,back)))if(path!=="rollback.json"&&!beneath.has(key(path)))beneath.set(key(path),readFileSync(join(folder,back,path),"utf8"));
 for(const path of JSON.parse(readFileSync(join(folder,back,"rollback.json"),"utf8")).new??[])if(!beneath.has(key(path)))beneath.set(key(path),null);
 say(`${name}: checked against the text before its landing (${back})`);
}
for(const folder of options.beneath)for(const path of filesBelow(folder))beneath.set(key(path),readFileSync(join(folder,path),"utf8"));
for(const path of options.absent)beneath.set(key(path),null);
const liveText=(path:string):string|null=>beneath.has(key(path))?beneath.get(key(path))!:existsSync(join(root,path))?readFileSync(join(root,path),"utf8"):null;

const above=new Map<string,string|null>(),names=new Map<string,string>();
for(const stage of options.stages){
 const document=JSON.parse(readFileSync(join(stage,"stage.json"),"utf8"));
 const stale:string[]=[];
 for(const [path,base] of Object.entries(document.bases as Record<string,string|null>)){
  const held=above.has(key(path))?above.get(key(path))!:liveText(path),next=(document.deletes??[]).includes(path)?null:readFileSync(join(stage,"tree",path),"utf8");
  if((held===null?null:sha(held))!==base&&held!==next)stale.push(path);
  above.set(key(path),next);names.set(key(path),path);
 }
 say(`${stage.split("/").pop()}: ${Object.keys(document.bases).length} paths${stale.length?`, ${stale.length} with a base that is not what lies below it: merge before landing`:""}`);
 for(const path of stale)say("  base moved: "+path);
}
const overlay=new Map([...beneath,...above]);
const changed=[...above.keys()].filter(path=>above.get(path)!==liveText(names.get(path)!)).map(path=>names.get(path)!);
const present=(path:string,tree:ReadonlyMap<string,string|null>):boolean=>tree.has(key(path))?tree.get(key(path))!==null:existsSync(join(root,path));

/** 📍️ The checked files and drift pairs the changed scripts stand for, as `repo typecheck` resolves them: a `.mjs` stands for its `.d.mts`. */
const touched=new Set<string>(),pairs=new Map<string,string>();
const ends=(path:string,list:readonly string[])=>list.find(extension=>path.endsWith(extension));
for(const path of changed){
 const declaration=ends(path,policy.declarationExtensions),script=ends(path,policy.scriptExtensions);
 if(!present(path,overlay))continue;
 if(declaration){touched.add(path);const other=path.slice(0,-declaration.length)+policy.scriptExtensions[0];if(present(other,overlay))pairs.set(path,other);}
 else if(script){const other=path.slice(0,-script.length)+policy.declarationExtensions[0];if(present(other,overlay)){touched.add(other);pairs.set(other,path);}}
 else if(ends(path,policy.checkExtensions))touched.add(path);
}

/** 🔗️ Every file of the scan roots, as the stages leave them, that imports a changed file by a relative specifier. */
function importers():string[]{
 const targets=rules.importKeysV1("x",changed.map(path=>`import "./${path}";`).join("\n")),wanted=new Set(targets.map(key));
 const seen=new Set<string>(),found:string[]=[];
 for(const scan of policy.scanRoots){
  const walk=(folder:string):void=>{for(const entry of readdirSync(join(root,folder),{withFileTypes:true})){
   if(policy.skipDirectories.includes(entry.name))continue;
   const path=folder+"/"+entry.name;
   if(entry.isDirectory())walk(path);else seen.add(path);
  }};
  walk(scan);
  for(const [path,text] of overlay)if(text!==null&&(names.get(path)??path).startsWith(scan+"/"))seen.add(names.get(path)??path);
 }
 for(const path of seen){
  if(!(ends(path,policy.checkExtensions)||ends(path,policy.declarationExtensions))||!present(path,overlay)||touched.has(path))continue;
  const text=overlay.get(key(path))??readFileSync(join(root,path),"utf8");
  if(rules.importKeysV1(path,text).some((target:string)=>wanted.has(key(target))))found.push(path);
 }
 return found.sort();
}
const reached=options.importers&&changed.length?importers():[];
say(`${changed.length} changed files, ${touched.size} checked scripts, ${reached.length} direct importers${reached.length>policy.limits.maximumImporters?` (repo typecheck judges none above ${policy.limits.maximumImporters})`:""}`);

if(touched.size+reached.length===0){
 if(options.json)writeFileSync(options.json,JSON.stringify({summary:{changed:changed.length,checked:0,importers:0,nothing:true},rows:[]},null,1));
 nothingChecked(changed.length===0);
}

const sources=new Map<string,unknown>(),consulted=new Map<string,number>();
/** 🎭️ One compiler program over the checkout with `tree` above it, configured as `repo typecheck` configures the project. */
function program(tree:ReadonlyMap<string,string|null>,project:{id:string;tsconfig:string},files:string[]){
 const absolute=new Map([...tree].map(([path,text])=>[key(join(root,path)),text])),folders=new Set<string>();
 for(const [path,text] of absolute)if(text!==null)for(let folder=dirname(path);folder.length>root.length;folder=dirname(folder))folders.add(folder);
 const read=(file:string):string|undefined=>{
  if(absolute.has(key(file)))return absolute.get(key(file))??undefined;
  const text=ts.sys.readFile(file);
  if(text!==undefined&&!file.includes("/node_modules/")&&!consulted.has(file))consulted.set(file,statSync(file).mtimeMs);
  return text;
 };
 const system={...ts.sys,readFile:read,fileExists:(file:string)=>absolute.has(key(file))?absolute.get(key(file))!==null:ts.sys.fileExists(file)};
 const configuration=JSON.parse(rules.typecheckConfigurationV1(root,project,files,tmpdir()));
 const parsed=ts.parseJsonConfigFileContent(configuration,system,root,undefined,join(root,"type-check-stage.tsconfig.json"));
 const settings={...parsed.options,incremental:false,tsBuildInfoFile:undefined};
 const host=ts.createCompilerHost(settings,true);
 Object.assign(host,{getCurrentDirectory:()=>root,readFile:read,fileExists:system.fileExists,
  directoryExists:(folder:string)=>folders.has(key(folder))||ts.sys.directoryExists(folder),
  realpath:(file:string)=>absolute.has(key(file))?file:ts.sys.realpath(file),
  getSourceFile:(file:string,version:unknown)=>{
   const text=read(file);if(text===undefined)return undefined;
   const id=project.id+"\0"+file+"\0"+sha(text);
   if(!sources.has(id))sources.set(id,ts.createSourceFile(file,text,version,true));
   return sources.get(id);
  }});
 return ts.createProgram(parsed.fileNames,settings,host);
}

type Row={file:string;line:number;column:number;code:string;message:string;source:string};
function check(tree:ReadonlyMap<string,string|null>,files:string[],label:string):Row[]{
 const groups=new Map<string,{project:{id:string;tsconfig:string};files:string[]}>(),rows:Row[]=[];
 for(const file of files){const project=rules.typecheckProjectOfV1(file,policy);(groups.get(project.id)??groups.set(project.id,{project,files:[]}).get(project.id)!).files.push(file);}
 for(const {project,files:members} of groups.values()){
  const built=program(tree,project,members);
  say(`${label}/${project.id}: ${built.getSourceFiles().length} sources for ${members.length} files`);
  for(const row of [...built.getOptionsDiagnostics(),...built.getGlobalDiagnostics()])rows.push({file:"",line:0,column:0,code:"TS"+row.code,message:ts.flattenDiagnosticMessageText(row.messageText," "),source:""});
  let done=0;
  for(const file of members){
   const source=built.getSourceFile(join(root,file));
   if(source)for(const row of [...built.getSyntacticDiagnostics(source),...built.getSemanticDiagnostics(source)]){
    const at=source.getLineAndCharacterOfPosition(row.start??0);
    rows.push({file,line:at.line+1,column:at.character+1,code:"TS"+row.code,message:ts.flattenDiagnosticMessageText(row.messageText," ").split(root+"/").join(""),source:source.text.split("\n")[at.line]!.trim()});
   }
   if(++done%25===0)say(`${label}/${project.id}: ${done}/${members.length}`);
  }
 }
 for(const [declaration,script] of pairs)if(files.includes(declaration)&&present(declaration,tree)&&present(script,tree)){
  const read=(path:string):string=>tree.get(key(path))??readFileSync(join(root,path),"utf8");
  for(const row of declarationDriftV1(read(script),read(declaration)))rows.push({file:declaration,line:0,column:0,code:"drift."+row.kind,message:row.name,source:row.name});
 }
 return rows;
}

const checked=[...new Set([...touched,...reached])].sort(),found=checked.length?check(overlay,checked,"stage"):[];
const again=[...new Set(found.map(row=>row.file))].filter(file=>file&&present(file,beneath));
const live=again.length?check(beneath,again,"live"):[],known=live.map(row=>row.file+"\0"+row.code+"\0"+row.source);
const rows=found.map(row=>{const at=known.indexOf(row.file+"\0"+row.code+"\0"+row.source);if(at>=0)known.splice(at,1);return {...row,age:at>=0?"old":"new",where:touched.has(row.file)?"changed":"importer"};});
for(const row of rows.sort((left,right)=>left.age.localeCompare(right.age)))console.log(`${row.age} ${row.where} ${row.file}:${row.line}:${row.column} ${row.code} ${row.message.slice(0,400)}`);
const moved=[...consulted].filter(([file,at])=>!existsSync(file)||statSync(file).mtimeMs!==at).map(([file])=>relative(root,file));
if(moved.length)console.log(`UNRELIABLE: ${moved.length} live files changed during the run, run again: ${moved.slice(0,5).join(" ")}`);
const summary={changed:changed.length,checked:touched.size,importers:reached.length,new:rows.filter(row=>row.age==="new").length,old:rows.filter(row=>row.age==="old").length,moved:moved.length,seconds:Math.round((Date.now()-started)/1000),peakMegabytes:Math.round(process.resourceUsage().maxRSS/1024)};
say(JSON.stringify(summary));
keepPeakV1(join(homedir(),".local/share/semio",TYPE_CHECK_PEAKS_V1),options.stages,summary.peakMegabytes);
if(options.json)writeFileSync(options.json,JSON.stringify({summary,rows},null,1));
process.exit(moved.length?3:rows.some(row=>row.where==="changed"||row.age==="new")?1:0);
