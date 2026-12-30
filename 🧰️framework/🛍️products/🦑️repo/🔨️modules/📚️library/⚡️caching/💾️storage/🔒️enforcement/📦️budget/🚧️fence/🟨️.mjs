import {createRequire,syncBuiltinESMExports} from "node:module";
import {tmpdir,userInfo} from "node:os";
import {basename,dirname,isAbsolute,join,relative,resolve,sep} from "node:path";
import {fileURLToPath,pathToFileURL} from "node:url";
import policy from "./🔣️.json" with {type:"json"};
import ledger from "../../../🧾️ledger/🔣️policy.json" with {type:"json"};
import {machineCommandRefusalV1,startedCommandsV1} from "./🧯️machine-commands/🟨️.mjs";
import journal from "../../../../../🏗️build/📜️change-journal/🔣️.json" with {type:"json"};

const require=createRequire(import.meta.url),fs=require("node:fs"),childProcess=require("node:child_process");
const {spawnSync}=childProcess,started=tmpdir(),{realpathSync,readFileSync,readlinkSync,readdirSync,statSync}=fs,realpath=realpathSync.native,installed=Symbol.for("semio.test.live-state.v1");
const GUARD="SEMIO_TEST_STATE_GUARD",LIVE="SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT",STATE="SEMIO_MACHINE_STATE_DIRECTORY",STORE=journal.store.environment;
const MOUNTED=new RegExp("^/(?:"+policy.mounts.join("|")+")/[^/]+(?:/|$)","u"),ARGUMENT=new RegExp(policy.storeArgument,"u");

/** 🎯️ What each writing call of `node:fs` touches, as `[argument, mode]`: `follow` writes through a link, `name` creates or replaces the entry itself, `remove` also takes everything below it. */
const WRITES={writeFile:[[0,"follow"]],appendFile:[[0,"follow"]],truncate:[[0,"follow"]],chmod:[[0,"follow"]],utimes:[[0,"follow"]],open:[[0,"follow"]],copyFile:[[1,"follow"]],cp:[[1,"follow"]],mkdir:[[0,"name"]],mkdtemp:[[0,"name"]],symlink:[[1,"name"]],link:[[0,"follow"],[1,"name"]],unlink:[[0,"remove"]],rm:[[0,"remove"]],rmdir:[[0,"remove"]],rename:[[0,"remove"],[1,"remove"]]};

/** 📍️ The physical spelling of a path that may not exist yet: the deepest existing ancestor resolved, the rest appended; a dangling link is followed. */
function physical(path,hops=0){
 try{return realpath(path);}catch{}
 if(hops<8)try{return physical(resolve(dirname(path),readlinkSync(path)),hops+1);}catch{}
 const parent=dirname(path);
 return parent===path?path:join(physical(parent,hops),basename(path));
}
const text=value=>typeof value==="string"?value:value instanceof URL?value.protocol==="file:"?fileURLToPath(value):undefined:value instanceof Uint8Array?Buffer.from(value).toString():undefined;
const below=(directory,path)=>path===directory||path.startsWith(directory+sep);
const caller=()=>(new Error().stack??"").split("\n").slice(1).map(row=>{try{return decodeURIComponent(row);}catch{return row;}}).find(row=>row.includes("/")&&!row.includes("/🚧️fence/🟨️.mjs"))??"";
const writing=flags=>typeof flags==="number"?(flags&(3|fs.constants.O_CREAT|fs.constants.O_TRUNC|fs.constants.O_APPEND))!==0:typeof flags==="string"&&/[wa+]/u.test(flags);

/** 🗺️ The directories no test process writes below, as `[part, path]`: the declared parts of `<checkout>/.cache` of every given checkout, of the live root and of the state directory the environment names, by their physical paths, linked cache partitions included. */
export function liveStateDirectoriesV1(checkouts,environment=process.env){
 const live=environment[LIVE],state=environment[STATE],out=new Map();
 for(const cache of [...[...checkouts,...live?[live]:[]].map(root=>join(root,".cache")),...state?[state]:[]])for(const part of policy.protected){
  const directory=join(cache,...part.split("/"));
  out.set(physical(directory),part);
  if(part==="b")try{for(const entry of readdirSync(directory,{withFileTypes:true}))if(entry.isSymbolicLink())out.set(physical(join(directory,entry.name)),part+"/"+entry.name);}catch{}
 }
 return [...out].map(([directory,part])=>[part,directory]);
}

/** 🏪️ The fleet store this machine really uses: `storeRoot` of the machine file of every given checkout, of the live root and of the state directory, as written and with its parent folder resolved. The store itself is never touched, and a parent below a mount is not resolved, so a mount that does not answer cannot hang the start; without a readable machine file there is no store. */
export function liveStoreRootsV1(checkouts,environment=process.env){
 const live=environment[LIVE],state=environment[STATE],out=new Set();
 for(const file of [...[...checkouts,...live?[live]:[]].map(root=>join(root,journal.store.machineFile)),...state?[join(state,relative(".cache",journal.store.machineFile))]:[]])try{
  const {storeRoot}=JSON.parse(readFileSync(file,"utf8"));
  if(typeof storeRoot!=="string"||!isAbsolute(storeRoot))continue;
  const written=resolve(storeRoot),parent=dirname(written);
  out.add(written);
  if(!MOUNTED.test(parent+sep))out.add(join(physical(parent),basename(written)));
 }catch{}
 return [...out];
}

const refusedV1=(key,operation,path)=>Object.assign(new Error(["en","de"].map(language=>policy[key][language].replace("{operation}",operation).replace("{path}",path)).join("\n")),{code:"SEMIO_LIVE_STATE",path});

/** 🎁️ The refusal of handing the live store to a program: its environment names it (an empty value included), or a store argument does. */
function handedV1(stores,operation,environment,words){
 if(!stores.length)return;
 const values=[environment[STORE],...words.map((word,index)=>{const match=ARGUMENT.exec(word);return match?match[1]??words[index+1]:undefined;})];
 const reaches=value=>value===""||[resolve(value),physical(resolve(value))].some(path=>stores.some(store=>below(store,path)));
 const hit=values.find(value=>value!==undefined&&reaches(value));
 return hit===undefined?undefined:refusedV1("handed",operation,hit===""?stores[0]:resolve(hit));
}

/** 🏡️ The home folder of the account as the system knows it, whatever `HOME` says. */
export function accountHomeV1(platform=process.platform){
 const ask={darwin:["/usr/bin/id",["-P"],8],linux:["/usr/bin/getent",["passwd",String(process.getuid?.())],5]}[platform];
 const found=ask&&String(spawnSync(ask[0],ask[1],{encoding:"utf8",timeout:5000}).stdout??"").trim().split(":")[ask[2]];
 return found&&isAbsolute(found)?found:userInfo().homedir;
}

/** 🏘️ The roots of the cache ledger that lie in the home folder `home`, as written and by their physical paths. */
export const homeRootsV1=home=>Object.values(ledger.roots).map(root=>root.directory.split("/")).filter(parts=>parts[0]==="~").flatMap(parts=>{const written=join(home,...parts.slice(1));return [...new Set([written,physical(written)])];});

/** 🛖️ Whether removing or renaming `target` would reach one of `roots` or a folder that holds one, outside the folders `own` of this test. */
function reachesHomeRootV1(roots,checkouts,target){
 const within=(folder,path)=>path===folder||path.startsWith(folder.endsWith(sep)?folder:folder+sep);
 const reached=roots.filter(root=>within(root,target)||within(target,root));
 if(!reached.length)return false;
 const own=[...checkouts,tmpdir(),started].map(folder=>physical(resolve(folder)));
 return reached.some(root=>!own.some(folder=>within(folder,target)&&!within(folder,root)));
}

/** 🚼️ Refuses, in a test process, to start a program with a command that changes this machine, or one that is handed the live store. */
function guardStartsV1(stores,holder,keys,checkouts,own){
 for(const key of keys)wrap(holder,key,function(original,args){
  const options=args.find(argument=>argument&&typeof argument==="object"&&!Array.isArray(argument));
  const words=[...args.flatMap(argument=>Array.isArray(argument)?argument:typeof argument==="string"?argument.split(/\s+/u):[]),...options?.cmd??[]].map(String);
  const environment=options?.env??process.env;
  const error=machineCommandRefusalV1(startedCommandsV1(key,args),{environment,cwd:options?.cwd?String(options.cwd):process.cwd(),checkouts,own})??handedV1(stores,key,environment,words);
  if(error)throw error;
  return original.apply(this,args);
 });
}

/** 🏭️ Whether `program` is a program of the product: a file below one of `checkouts` outside every test, fixture, cache and ticket folder. */
export function productProgramV1(program,checkouts){
 if(program===undefined||/\.test\.[cm]?[jt]sx?$/u.test(program))return false;
 const file=physical(resolve(program));
 return checkouts.map(checkout=>physical(checkout)).some(root=>file.startsWith(root+sep)&&!relative(root,file).split(sep).some(segment=>policy.testSegments.includes(segment)));
}

/** 🧷️ Replaces `holder[key]` by `refuse(original, arguments)`, keeping the properties of the original. */
function wrap(holder,key,refuse){
 const original=holder[key];
 if(typeof original!=="function")return;
 const guarded=function(...args){return refuse.call(this,original,args);};
 for(const own of Reflect.ownKeys(original))if(own!=="length"&&own!=="name"&&own!=="prototype")Object.defineProperty(guarded,own,Object.getOwnPropertyDescriptor(original,own));
 holder[key]=guarded;
}

/** 👶️ Lets `Bun.spawn` without `env` hand down the environment as it is now, as `node:child_process` does; by itself it uses the one of the start. */
function passEnvironmentV1(){
 if(process.versions.bun)for(const key of ["spawn","spawnSync"])wrap(Bun,key,function(original,args){
  const at=Array.isArray(args[0])?1:0,options=at?args[1]??{}:args[0];
  return original.apply(this,options.env?args:Object.assign([...args],{[at]:{...options,env:{...process.env}}}));
 });
}

/** 🚧️ Refuses every write of this process below `directories`, except the lease parts written by the lease module itself (`custody`), every write below `stores`, every removal or renaming that reaches a cache root in the home folder of the account, and every start of a program that is handed one of them, in English and German; `node:fs` (sync, callback, promises, streams), `Bun.write` and `Bun.file` writers. Children that inherit the environment get the same guard. @see https://bun.sh/docs/test/mocks#module-mocks-with-mock-module */
export function installLiveStateGuardV1(directories,stores=[],checkouts=[],account=accountHomeV1,own=[]){
 let homeRoots;
 if(globalThis[installed])return;
 globalThis[installed]=true;
 const made=[...own];
 /** 🌱️ Keeps the temporary folders this process made: they are its own, wherever they lie. */
 const kept=path=>{made.push(String(path));return path;};
 const protectedDirectories=[...directories,...stores.map(store=>["store",store])];
 const granted=(part,directory,target)=>{
  const at=below(directory,target)?[part,...relative(directory,target).split(sep).filter(Boolean)].join("/"):part;
  if(!policy.custody.parts.some(row=>at===row||at.startsWith(row+"/")))return false;
  const row=caller();
  return row.includes(policy.custody.module)&&!row.includes("/🧪️tests/");
 };
 const refusal=(operation,value,mode,options)=>{
  const given=text(value);
  if(given===undefined)return;
  const absolute=resolve(given),target=mode==="follow"?physical(absolute):join(physical(dirname(absolute)),basename(absolute));
  if(mode==="remove"&&reachesHomeRootV1(homeRoots??=homeRootsV1(account()),checkouts,target))return refusedV1("home",operation,target);
  const hits=protectedDirectories.filter(([part,directory])=>below(directory,target)||part==="store"&&below(directory,absolute)||mode==="remove"&&below(target,directory));
  if(!hits.length||hits.every(([part,directory])=>granted(part,directory,target)))return;
  if(operation.startsWith("mkdir")&&(options===true||options?.recursive)&&statSync(target,{throwIfNoEntry:false})?.isDirectory())return;
  return refusedV1(hits.some(([part])=>part==="store")?"store":"refused",operation,target);
 };
 const check=(name,operation,args)=>{
  if(name==="open"&&!writing(args[1]))return;
  for(const [index,mode] of WRITES[name]){const error=refusal(operation,args[index],mode,args[1]);if(error)return error;}
 };
 for(const name of Object.keys(WRITES)){
  wrap(fs,name+"Sync",function(original,args){const error=check(name,name+"Sync",args);if(error)throw error;const result=original.apply(this,args);return name==="mkdtemp"?kept(result):result;});
  wrap(fs,name,function(original,args){const error=check(name,name,args),done=args.at(-1);if(!error)return original.apply(this,args);if(typeof done!=="function")throw error;process.nextTick(done,error);});
  wrap(fs.promises,name,function(original,args){const error=check(name,name,args);return error?Promise.reject(error):name==="mkdtemp"?original.apply(this,args).then(kept):original.apply(this,args);});
 }
 wrap(fs,"createWriteStream",function(original,args){const error=refusal("createWriteStream",args[0],"follow");if(error)throw error;return original.apply(this,args);});
 guardStartsV1(stores,childProcess,["spawn","spawnSync","exec","execSync","execFile","execFileSync","fork"],checkouts,made);
 if(process.versions.bun){
  const {mock}=require("bun:test");
  for(const [name,real] of [["fs",fs],["fs/promises",fs.promises],["child_process",childProcess]])for(const specifier of [name,"node:"+name])mock.module(specifier,()=>({...real,default:real}));
  wrap(Bun,"write",function(original,args){const error=refusal("Bun.write",typeof args[0]?.name==="string"?args[0].name:args[0],"follow");return error?Promise.reject(error):original.apply(this,args);});
  wrap(Bun,"file",function(original,args){
   const file=original.apply(this,args),path=text(args[0]);
   if(path!==undefined)for(const [key,mode] of [["writer","follow"],["write","follow"],["delete","remove"],["unlink","remove"]])wrap(file,key,function(method,rest){const error=refusal("Bun.file."+key,path,mode);if(error)throw error;return method.apply(file,rest);});
   return file;
  });
  passEnvironmentV1();
  guardStartsV1(stores,Bun,["spawn","spawnSync"],checkouts,made);
 }else syncBuiltinESMExports();
}

/** 🧪️ Installs the guard of a test process from what its environment and machine file named at start, or from what its parent test process handed down (refusing to start when it was handed the live store), drops an inherited store variable that names the live store, and hands it down to its own Bun and Node children. A product program that a test starts is the product, not the test: it and its children keep their own rights. */
export function guardLiveStateV1(checkouts,environment=process.env,ports={}){
 const inherited=environment[GUARD]?JSON.parse(environment[GUARD]):undefined;
 const handed=inherited&&handedV1(inherited.stores,"start",environment,process.argv.slice(1));
 if(handed)throw handed;
 if(inherited&&productProgramV1(process.argv[1],inherited.checkouts)){delete environment[GUARD];passEnvironmentV1();return;}
 const live=environment[LIVE],guard=inherited??{checkouts:[...checkouts,...live?[live]:[]],directories:liveStateDirectoriesV1(checkouts,environment),stores:liveStoreRootsV1(checkouts,environment),home:(ports.account??accountHomeV1)(),own:ports.own??[]};
 if(!inherited&&handedV1(guard.stores,"start",environment,[]))delete environment[STORE];
 environment[GUARD]=JSON.stringify(guard);
 const self=fileURLToPath(import.meta.url),hand=(name,option)=>{if(!environment[name]?.includes(option))environment[name]=[option,environment[name]].filter(Boolean).join(" ");};
 if(!/\s/u.test(self))hand("BUN_OPTIONS","--preload="+self);
 hand("NODE_OPTIONS","--import="+pathToFileURL(self).href);
 installLiveStateGuardV1(guard.directories,guard.stores,guard.checkouts,()=>guard.home,guard.own);
}

if(process.env[GUARD])guardLiveStateV1([]);
