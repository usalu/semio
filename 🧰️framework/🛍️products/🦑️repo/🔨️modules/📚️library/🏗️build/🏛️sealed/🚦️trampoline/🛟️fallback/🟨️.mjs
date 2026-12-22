import {spawn} from "node:child_process";
import {createHash} from "node:crypto";
import {closeSync,cpSync,createReadStream,lstatSync,mkdirSync,mkdtempSync,openSync,readdirSync,readFileSync,rmSync} from "node:fs";
import {constants,tmpdir} from "node:os";
import {delimiter,dirname,join} from "node:path";
import schema from "./🔣️.json" with {type:"json"};
import sealed from "../../🔣️.json" with {type:"json"};

const policy=Object.fromEntries(Object.entries(schema.properties).map(([key,value])=>[key,value.const]));
const hash=bytes=>createHash("sha256").update(bytes).digest("hex");
const validDigest=value=>typeof value==="string"&&/^[a-f0-9]{64}$/u.test(value);
const read=path=>{try{return JSON.parse(readFileSync(path,"utf8"));}catch{return undefined;}};
const fill=(text,values)=>text.replace(/\{(\w+)\}/gu,(whole,key)=>key in values?String(values[key]):whole);

/** 🛟️ The intact stored generations of the door, newest first: the current pointer, then each previous digest whose receipt names a loader; a generation counts only when its snapshot and loader hash to their names and every content its manifest names is in the store and hashes to its name.
 * @see ./🔣️.json the policy, ../🟦️.ts the trampoline that runs the same store normally */
export function storedGenerationsV1(root,options={}){
 const doorEntry=options.doorEntry??policy.doorEntry,directory=join(root,...(options.cacheDirectory??policy.storeDirectory).split("/"),hash(doorEntry).slice(0,policy.entryKeyCharacters)),current=read(join(directory,"current.json")),intact=options.intact??((path,digest)=>{try{return hash(readFileSync(path))===digest;}catch{return false;}});
 const holds=options.holds??((store,text)=>{try{return JSON.parse(text).files.every(file=>validDigest(file.sha256)&&hash(readFileSync(join(store,policy.contentsDirectory,file.sha256.slice(0,policy.contentsFanout),file.sha256)))===file.sha256);}catch{return false;}});
 if(current?.version!==1||current.entry!==doorEntry||!Array.isArray(current.previous)||current.previous.length>sealed.keepPrevious)return [];
 const rows=[{digest:current.digest,loader:current.loader,rank:0}];
 for(const [index,digest] of current.previous.entries()){
  if(!validDigest(digest))continue;
  const receipt=read(join(directory,digest+".seal.json"));
  if(receipt?.entry!==doorEntry||receipt.digest!==digest)continue;
  rows.push({digest,loader:receipt.loader,rank:index+1});
 }
 return rows.filter(row=>validDigest(row.digest)&&validDigest(row.loader)&&intact(join(directory,row.loader+".loader.js"),row.loader)&&intact(join(directory,row.digest+".json"),row.digest)&&holds(dirname(directory),readFileSync(join(directory,row.digest+".json"),"utf8"))).map(row=>({...row,snapshot:join(directory,row.digest+".json"),loaderFile:join(directory,row.loader+".loader.js")}));
}

/** 🪂️ A module directory that lets the stored door resolve the third-party packages it leaves external while the dependency store of the checkout dangles: each package of the policy is copied (a plain tree below a `node_modules` folder, so the installed-version check of the stored door reads its own `package.json` and not the cache path) from the newest `<version>@@@1` entry of the download cache of the tools image, which is a different image from the dependency image and survives its retirement. The caller releases the owned directory after use. Answers `undefined` when no package is found.
 * @see ./🔣️.json the policy, ./🧪️tests/🟦️.ts */
export function rescueModulePathV1(root,{packages=policy.rescuePackages,downloads=policy.downloadsDirectory,suffix=policy.rescueVersionSuffix,temporary=tmpdir()}={}){
 const base=join(root,...downloads.split("/")),found=[];
 for(const name of packages){
  const folder=join(base,...name.split("/"));
  try{const version=readdirSync(folder).filter(entry=>entry.endsWith(suffix)&&read(join(folder,entry,"package.json"))?.name===name).sort().at(-1);if(version)found.push([name,join(folder,version)]);}catch{}
 }
 if(found.length===0)return undefined;
 const staging=mkdtempSync(join(temporary,"semio-rescue-")),directory=join(staging,"node_modules");
 const identity=lstatSync(staging,{bigint:true});
 const release=()=>{
  const current=lstatSync(staging,{bigint:true,throwIfNoEntry:false});
  if(current?.dev===identity.dev&&current.ino===identity.ino)rmSync(staging,{recursive:true,force:true,maxRetries:3});
 };
 try{
  for(const[name,target]of found){const copy=join(directory,...name.split("/"));mkdirSync(dirname(copy),{recursive:true});cpSync(target,copy,{recursive:true,dereference:true});}
  return {directory,release};
 }catch(error){release();throw error;}
}

/** 🛟️ Runs the command on the newest intact stored generation of the door after the live sealed modules failed to import, says so in English and German, and answers its exit status; with none intact it explains and answers 75 so a caller retries.
 * @see ./🧪️tests/🟦️.ts 
 * @param {{root:any;argv:any;environment:any;error:any;spawnDoor?:any;say?:any;doorEntry?:string;cacheDirectory?:string;generations?:any;rescue?:(root:any)=>string|undefined}} options
 */
export async function runStoredGenerationV1({root,argv,environment,error,spawnDoor=spawnStoredDoorV1,say=text=>process.stderr.write(text),doorEntry=policy.doorEntry,cacheDirectory=policy.storeDirectory,generations,rescue}){
 const reason=String(error?.message??error).replace(/\s+/gu," ").slice(0,200),texts=policy.texts;
 if(environment[policy.pinVariable]||environment[sealed.modeVariable]==="promote"){
  say(["en","de"].map(language=>fill(texts[language].refused,{reason})).join("\n")+"\n");return policy.unavailableExit;
 }
 const generation=(generations??storedGenerationsV1(root,{doorEntry,cacheDirectory}))[0];
 if(!generation){say(["en","de"].map(language=>fill(texts[language].none,{reason})).join("\n")+"\n");return policy.unavailableExit;}
 say(["en","de"].map(language=>fill(texts[language].using,{reason,digest:generation.digest.slice(0,12),rank:generation.rank===0?texts[language].current:fill(texts[language].previous,{index:generation.rank})})).join("\n")+"\n");
 const owned=rescue?undefined:rescueModulePathV1(root);
 const modules=rescue?rescue(root):owned?.directory;
 try{
  return await spawnDoor({root,argv,environment:modules?{...environment,NODE_PATH:[modules,environment.NODE_PATH].filter(Boolean).join(delimiter)}:environment,generation});
 }finally{owned?.release();}
}

/** 🚀️ Spawns one stored door generation the way the trampoline does: loader file, digest and role first, the snapshot on the fourth descriptor and a start report pipe on the fifth; signals are forwarded. */
export function spawnStoredDoorV1({root,argv,environment,generation}){
 return new Promise(accept=>{
  let snapshot,child;
  try{
   if(process.platform!=="win32")snapshot=openSync(generation.snapshot,"r");
   child=spawn(process.execPath,[generation.loaderFile,generation.digest,policy.doorRole,...argv],{windowsHide:true,stdio:["inherit","inherit","inherit",snapshot??"pipe","pipe"],env:{...environment,[policy.rootVariable]:root,[policy.contentsEnvironment]:dirname(dirname(generation.snapshot)),BUN_RUNTIME_TRANSPILER_CACHE_PATH:"0"}});
  }catch{accept(policy.unavailableExit);return;}
  finally{if(snapshot!==undefined)closeSync(snapshot);}
  const feed=child.stdio[3];
  if(feed){feed.on("error",()=>{});createReadStream(generation.snapshot).on("error",()=>feed.end()).pipe(feed);}
  const forwards=["SIGINT","SIGTERM","SIGHUP"].map(signal=>[signal,()=>{try{child.kill(signal);}catch{}}]);
  for(const[signal,forward] of forwards)process.on(signal,forward);
  child.stdio[4]?.resume();
  child.on("error",()=>{});
  child.once("close",(status,signal)=>{
   for(const[signal,forward] of forwards)process.off(signal,forward);
   accept(child.pid===undefined?policy.unavailableExit:status??(signal?128+(constants.signals[signal]??0):1));
  });
 });
}
