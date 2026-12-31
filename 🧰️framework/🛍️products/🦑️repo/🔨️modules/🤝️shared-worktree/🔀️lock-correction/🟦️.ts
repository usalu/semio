/** 🔀️ Corrects `Cargo.lock` files with Cargo's own rules: given a checkout, an overlay over it and the workspaces by name, it answers for each with the corrected lock and Cargo's verdict. Cargo works in a folder of links to the checkout in which every file it may write is a copy, always offline; nothing is written to the checkout and no stage is made.
 *
 * Cargo starts at the root of the file system with an environment of its own, so neither the place of the folder of links nor the caller's variables bring in a configuration.
 *
 * `cargo metadata --offline` completes the lock and `--locked` judges the result. It is chosen over `cargo update --workspace` because it changes the old lock least; a result that adds, removes or re-sums a package with a `source` is never called fitting.
 * @see https://doc.rust-lang.org/cargo/commands/cargo-metadata.html */
import {spawn} from "node:child_process";
import {constants,copyFileSync,existsSync,linkSync,lstatSync,mkdirSync,mkdtempSync,readdirSync,readFileSync,rmSync,statSync,symlinkSync,unlinkSync,writeFileSync} from "node:fs";
import {copyFile,readdir} from "node:fs/promises";
import {homedir,tmpdir} from "node:os";
import {delimiter,dirname,join,parse,posix,relative} from "node:path";
import {setImmediate as yielded} from "node:timers/promises";
import {runtimeParseTomlV1} from "../../../../../🔨️modules/⚙️runtime/📄️parse/🟦️.ts";

/** 🧰️ The Cargo and rustc that are asked. */
export type LockCargoV1=Readonly<{cargo:string;rustc:string}>;
export type LockPhaseOfCorrectionV1="laying"|"correcting"|"judging";
export type LockStepV1=Readonly<{phase:LockPhaseOfCorrectionV1;done:number;total:number;workspace:string}>;
/** 📨️ `overlay` is a map of repository-relative path to text (`null`: deleted) or a stage folder; `workspaces` are folders with a `Cargo.lock`. `homes` are Cargo homes with an index, asked in turn and then as their union, which is kept in `keep`. */
export type LockRequestV1=Readonly<{root:string;workspaces:readonly string[];overlay?:ReadonlyMap<string,string|null>|string;homes?:readonly string[];tools?:LockCargoV1;keep?:string;signal?:AbortSignal;milliseconds?:number;progress?(step:LockStepV1):void}>;
/** 📤️ `lock` is the corrected text, or the old one where there is none; `outside` names the packages that would change; `detail` is `no-index`, `not-root` or what Cargo said. */
export type LockAnswerV1=Readonly<{verdict:"fits"|"refused"|"unjudged"|"outside";lock:string;outside:readonly string[];detail:string}>;

type Package={name:string;version:string;source?:string;checksum?:string};
type Manifest={workspace?:unknown;package?:{workspace?:string}};
type Said=Readonly<{verdict:"fits"|"refused"|"unjudged";detail:string}>;

const lockOf=(workspace:string):string=>posix.join(workspace,"Cargo.lock");
const outside=(lock:string):ReadonlyMap<string,string>=>new Map(((runtimeParseTomlV1(lock) as {package?:Package[]}).package??[]).flatMap(row=>row.source===undefined?[]:[[`${row.name} ${row.version} ${row.source}`,row.checksum??""] as const]));

/** 🧳️ The outside packages that differ: `+` added, `-` removed, `~` another checksum; a changed version is one removed and one added. */
export function lockOutsideV1(before:string,after:string):readonly string[]{
 const old=outside(before),fresh=outside(after),say=(mark:string,key:string):string=>mark+key.split(" ").slice(0,2).join(" ");
 return [...[...fresh.keys()].filter(key=>!old.has(key)).map(key=>say("+",key)),...[...old.keys()].filter(key=>!fresh.has(key)).map(key=>say("-",key)),...[...old].filter(([key,sum])=>fresh.has(key)&&fresh.get(key)!==sum).map(([key])=>say("~",key))].sort();
}

/** 🏡️ Whether the folder of `manifest` is the workspace root Cargo will find, and so the only place it writes: it declares a workspace, or it points nowhere and no manifest above it declares one. */
export function lockRootedV1(manifest:string,above:readonly string[]):boolean{
 const own=runtimeParseTomlV1(manifest) as Manifest;
 return own.workspace!==undefined||own.package?.workspace===undefined&&above.every(text=>(runtimeParseTomlV1(text) as Manifest).workspace===undefined);
}

/** ⚖️ What Cargo's answer says about a lock; it compares the lock before it needs any package file. */
export function lockSaidV1(status:number|null,errors:string):Said{
 const text=errors.split(/\s+/u).join(" ");
 if(status===0||/failed to download|unable to get packages|attempting to make an HTTP request/u.test(text))return {verdict:"fits",detail:""};
 return {verdict:/--locked was passed|cannot update the lock file/u.test(text)?"refused":"unjudged",detail:text.slice(0,300)};
}

/** 🧰️ The Cargo and rustc of the toolchain the checkout pins, called directly so that no shim and no wrapper is involved. */
export function lockToolchainV1(root:string):LockCargoV1{
 const channel=(runtimeParseTomlV1(readFileSync(join(root,"rust-toolchain.toml"),"utf8")) as {toolchain:{channel:string}}).toolchain.channel;
 const toolchains=join(process.env.RUSTUP_HOME??join(homedir(),".rustup"),"toolchains");
 const found=readdirSync(toolchains).find(name=>name===channel||name.startsWith(channel+"-"));
 if(!found)throw Error("lock-correction: toolchain "+channel+" is not installed");
 const suffix=process.platform==="win32"?".exe":"";
 return {cargo:join(toolchains,found,"bin","cargo"+suffix),rustc:join(toolchains,found,"bin","rustc"+suffix)};
}

/** 🗺️ The overlay as a map: a stage folder gives its `tree` or `objects` files and its deletions. */
export function lockOverlayV1(overlay:LockRequestV1["overlay"]):ReadonlyMap<string,string|null>{
 if(typeof overlay!=="string")return overlay??new Map();
 const stage=JSON.parse(readFileSync(join(overlay,"stage.json"),"utf8")) as {bases:Record<string,string|null>;deletes?:string[];objects?:Record<string,string>};
 return new Map([...Object.keys(stage.bases).map(path=>{
  const file=stage.objects?.[path]?join(overlay,"objects",stage.objects[path]):join(overlay,"tree",path);
  return [path,existsSync(file)?readFileSync(file,"utf8"):undefined] as const;
 }).filter((row):row is readonly [string,string]=>row[1]!==undefined),...(stage.deletes??[]).map(path=>[path,null] as const)]);
}

/** 🪞️ Lays a folder of links to the checkout in which only `files` are real (`null`: absent). */
export async function lockMirrorV1(root:string,work:string,files:ReadonlyMap<string,string|null>,signal?:AbortSignal):Promise<void>{
 const opened=new Set<string>();
 const link=(from:string,to:string):void=>{
  const directory=statSync(from,{throwIfNoEntry:false})?.isDirectory()===true;
  try{symlinkSync(from,to,directory?"junction":"file");}
  catch(error){if(directory)throw error;try{linkSync(from,to);}catch{copyFileSync(from,to);}}
 };
 const open=(directory:string):void=>{
  if(opened.has(directory))return;
  if(directory!==".")open(posix.dirname(directory));
  opened.add(directory);
  const target=join(work,directory);
  if(lstatSync(target,{throwIfNoEntry:false})?.isSymbolicLink())unlinkSync(target);
  mkdirSync(target,{recursive:true});
  for(const name of existsSync(join(root,directory))?readdirSync(join(root,directory)):[])if(![".cache",".git",".cargo"].includes(name)&&!lstatSync(join(target,name),{throwIfNoEntry:false}))link(join(root,directory,name),join(target,name));
 };
 for(const[path,content]of files){
  await yielded();
  signal?.throwIfAborted();
  open(posix.dirname(path));
  const target=join(work,path);
  rmSync(target,{force:true});
  if(content!==null)writeFileSync(target,content);
 }
}

const indexed=(home:string):boolean=>existsSync(join(home,"registry","index"));
const entriesOf=(data:Buffer):{head:Buffer;rows:Map<string,string>}=>{
 const parts=data.subarray(5).toString("latin1").split("\0"),rows=new Map<string,string>();
 for(let at=1;at<parts.length-1;at+=2)rows.set(parts[at]!,parts[at+1]!);
 return {head:Buffer.concat([data.subarray(0,5),Buffer.from(parts[0]+"\0","latin1")]),rows};
};

/** 🤝️ One Cargo home with every entry of all indexes; the versions of a crate that several know are joined. */
export async function lockUnionV1(target:string,homes:readonly string[],signal?:AbortSignal):Promise<string>{
 const index=join(target,"registry","index");
 rmSync(target,{recursive:true,force:true});
 for(const home of homes){
  const other=join(home,"registry","index");
  for(const entry of await readdir(other,{recursive:true,withFileTypes:true})){
   signal?.throwIfAborted();
   if(!entry.isFile())continue;
   const source=join(entry.parentPath,entry.name),path=relative(other,source),there=join(index,path);
   if(!existsSync(there)){mkdirSync(dirname(there),{recursive:true});await copyFile(source,there,constants.COPYFILE_FICLONE);}
   else if(path.split(/[\\/]/u).includes(".cache")){
    const have=entriesOf(readFileSync(there)),more=entriesOf(readFileSync(source));
    if([...more.rows.keys()].every(version=>have.rows.has(version)))continue;
    writeFileSync(there,Buffer.concat([have.head,Buffer.from([...new Map([...more.rows,...have.rows])].map(([version,record])=>version+"\0"+record+"\0").join(""),"latin1")]));
   }
  }
 }
 return target;
}

const KEPT=["SystemRoot","SystemDrive","ComSpec","PATHEXT","TEMP","TMP"];

/** 🧼️ The whole environment of a Cargo question, built from nothing. No compiler wrapper is asked for, whatever a config file says: `metadata` compiles nothing, so no build guard is touched. */
const environment=(tools:LockCargoV1,home:string):Record<string,string>=>({...Object.fromEntries(process.platform==="win32"?KEPT.flatMap(name=>process.env[name]===undefined?[]:[[name,process.env[name]!]]):[]),HOME:home,USERPROFILE:home,CARGO_HOME:home,RUSTC:tools.rustc,RUSTC_WRAPPER:"",RUSTC_WORKSPACE_WRAPPER:"",PATH:[dirname(tools.cargo),"/usr/bin","/bin"].join(delimiter)});

const ask=(tools:LockCargoV1,manifest:string,home:string,locked:boolean,signal:AbortSignal|undefined,milliseconds:number):Promise<Said>=>new Promise(done=>{
 const child=spawn(tools.cargo,["metadata",...locked?["--locked"]:[],"--offline","--format-version","1","--manifest-path",manifest],{cwd:parse(manifest).root,stdio:["ignore","ignore","pipe"],windowsHide:true,env:environment(tools,home)});
 let errors="";
 const end=()=>{child.kill("SIGKILL");child.stderr!.destroy();},timer=setTimeout(end,milliseconds);
 signal?.addEventListener("abort",end,{once:true});
 if(signal?.aborted)end();
 child.stderr!.on("data",chunk=>{errors=(errors+chunk).slice(-65536);});
 const close=(status:number|null):void=>{clearTimeout(timer);signal?.removeEventListener("abort",end);done(lockSaidV1(status,errors));};
 child.on("error",error=>{errors=String(error.message);close(1);});
 child.on("close",close);
});

const above=(read:(path:string)=>string|undefined,workspace:string):readonly string[]=>{
 const found:string[]=[];
 for(let at=workspace;at!=="."&&at!=="";){
  at=posix.dirname(at);
  const text=read(posix.join(at,"Cargo.toml"));
  if(text!==undefined)found.push(text);
 }
 return found;
};

/** 🧑‍⚖️ Corrects the locks of `workspaces` in one folder of links, which is removed again; an abort ends Cargo and rejects. */
export async function lockCorrectionV1(request:LockRequestV1):Promise<ReadonlyMap<string,LockAnswerV1>>{
 const{root,workspaces,signal,milliseconds=300_000}=request,overlay=lockOverlayV1(request.overlay),found=new Map<string,LockAnswerV1>(),total=workspaces.length;
 const read=(path:string):string|undefined=>{
  if(overlay.has(path))return overlay.get(path)??undefined;
  try{return readFileSync(join(root,path),"utf8");}catch{return undefined;}
 };
 const step=(phase:LockPhaseOfCorrectionV1,workspace:string):void=>request.progress?.({phase,done:found.size,total,workspace});
 const work=mkdtempSync(join(tmpdir(),"lock-correction-")),mirror=join(work,"tree");
 try{
  const files=new Map(overlay),rooted:string[]=[];
  for(const workspace of workspaces){
   const before=read(lockOf(workspace))??"";
   let own=false;
   try{own=lockRootedV1(read(posix.join(workspace,"Cargo.toml"))!,above(read,workspace));}catch{}
   if(!own){found.set(workspace,{verdict:"unjudged",lock:before,outside:[],detail:"not-root"});continue;}
   files.set(lockOf(workspace),before);
   rooted.push(workspace);
  }
  if(rooted.length){
   step("laying",rooted[0]!);
   await lockMirrorV1(root,mirror,files,signal);
  }
  const tools=rooted.length?request.tools??lockToolchainV1(root):undefined,known=(request.homes??[join(root,".cache","b","r","m","cargo","home"),join(homedir(),".cargo")]).filter(indexed);
  let union:string|undefined;
  for(const workspace of rooted){
   const lock=join(mirror,lockOf(workspace)),manifest=join(mirror,workspace,"Cargo.toml"),before=files.get(lockOf(workspace))!;
   let said:Said={verdict:"unjudged",detail:"no-index"},home="";
   step("correcting",workspace);
   for(let at=0;at<known.length+(known.length>1?1:0)&&said.verdict!=="fits";at++){
    signal?.throwIfAborted();
    home=at<known.length?known[at]!:union??=await lockUnionV1(join(request.keep??work,"index"),known,signal);
    writeFileSync(lock,before);
    said=await ask(tools!,manifest,home,false,signal,milliseconds);
   }
   signal?.throwIfAborted();
   let answer:LockAnswerV1={verdict:"unjudged",lock:before,outside:[],detail:said.detail};
   if(said.verdict==="fits"){
    const after=readFileSync(lock,"utf8"),differs=lockOutsideV1(before,after);
    if(differs.length)answer={verdict:"outside",lock:after,outside:differs,detail:""};
    else{
     step("judging",workspace);
     const judged=await ask(tools!,manifest,home,true,signal,milliseconds);
     signal?.throwIfAborted();
     answer={verdict:judged.verdict,lock:after,outside:[],detail:judged.detail};
    }
   }
   writeFileSync(lock,before);
   found.set(workspace,answer);
   step(answer.verdict==="fits"?"judging":"correcting",workspace);
  }
 }finally{rmSync(work,{recursive:true,force:true});}
 return found;
}
