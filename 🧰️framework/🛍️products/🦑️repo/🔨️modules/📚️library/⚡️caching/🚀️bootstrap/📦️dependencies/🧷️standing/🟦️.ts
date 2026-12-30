import{existsSync,lstatSync,readdirSync,readFileSync,realpathSync}from"node:fs";
import{dirname,join,resolve}from"node:path";
import{isDeepStrictEqual}from"node:util";
import{pythonEnvironmentMissingV1}from"../../../../../../../../🔨️modules/🏃️process/🏗️build/🧰️toolchains/🟦️.ts";
import{resolveBuildHelpLanguageV1}from"../../../../🏗️build/⚙️operations/🗣️language/🟦️.ts";
import registry from"../../../../🎛️commands/🗂️registry/🔣️.json"with{type:"json"};

type Lock=Readonly<{lockfileVersion?:number;workspaces?:Record<string,Record<string,unknown>>;packages?:Record<string,unknown>;patchedDependencies?:Record<string,string>;trustedDependencies?:string[];overrides?:unknown}>;
const SECTIONS=["dependencies","devDependencies","optionalDependencies","peerDependencies"]as const;

/** 🔣️ Reads the text of a Bun lock, which allows trailing commas. */
export const parse=(text:string):Lock=>JSON.parse(text.replace(/("(?:[^"\\]|\\.)*")|,(?=\s*[}\]])/gu,(_,quoted:string|undefined)=>quoted??""));
const within=(next:Record<string,unknown>|undefined,previous:Record<string,unknown>|undefined):boolean=>Object.entries(next??{}).every(([key,value])=>previous!==undefined&&Object.hasOwn(previous,key)&&isDeepStrictEqual(previous[key],value));

/** ➖️ The packages the previous lock installed and the next one no longer names, sorted; nothing when the next lock asks for anything the previous one did not already install.
 * @see ./🧪️tests/🟦️.ts */
export function lockRemovalsV1(previousText:string,nextText:string):readonly string[]|undefined{
 const previous=parse(previousText),next=parse(nextText);
 const covered=previous.lockfileVersion===next.lockfileVersion&&isDeepStrictEqual(previous.overrides,next.overrides)&&within(next.packages,previous.packages)&&within(next.patchedDependencies,previous.patchedDependencies)
  &&(next.trustedDependencies??[]).every(name=>previous.trustedDependencies?.includes(name))
  &&Object.entries(next.workspaces??{}).every(([name,workspace])=>{const before=previous.workspaces?.[name];return before!==undefined&&SECTIONS.every(section=>within(workspace[section]as Record<string,unknown>|undefined,before[section]as Record<string,unknown>|undefined));});
 return covered?Object.keys(previous.packages??{}).filter(name=>!Object.hasOwn(next.packages??{},name)).sort():undefined;
}

type InstalledV1=Readonly<{installedLock:string;nextLock:string;direct:boolean;patches:readonly string[]}>;

/** 🔎️ The complete generation behind the root `node_modules` link: its lock read with member names, and the patches whose content it does not hold; throws when there is none. */
function installed(workspace:string):InstalledV1|undefined{
 const link=join(workspace,"node_modules");
 if(!lstatSync(link).isSymbolicLink())return undefined;
 const stage=dirname(realpathSync(link)),ready=JSON.parse(readFileSync(join(stage,"bindings.json"),"utf8"))as Readonly<{members?:readonly Readonly<{member:string;slot:number}>[]}>;
 const slots=new Map((ready.members??[]).map(row=>[String(row.slot),row.member]));
 const installedLock=readFileSync(join(stage,"bun.lock"),"utf8").replace(/"([^"\\]*@workspace:)?w\/(\d+)"/gu,(token,prefix:string|undefined,slot:string)=>slots.has(slot)?JSON.stringify(`${prefix??""}${slots.get(slot)}`):token);
 const nextLock=readFileSync(join(workspace,"bun.lock"),"utf8"),members=existsSync(join(stage,"w"))?readdirSync(join(stage,"w")).map(name=>join(stage,"w",name,"node_modules")):[],trees=[join(stage,"node_modules"),...members];
 const direct=Object.values(parse(nextLock).workspaces??{}).flatMap(row=>["dependencies","devDependencies"].flatMap(section=>Object.keys((row[section]??{})as object)));
 const declared=(root:string):Record<string,string>=>JSON.parse(readFileSync(join(root,"package.json"),"utf8")).patchedDependencies??{},staged=declared(stage);
 const patches=Object.entries(declared(workspace)).filter(([name,file])=>staged[name]===undefined||!existsSync(resolve(stage,staged[name]!))||!readFileSync(resolve(stage,staged[name]!)).equals(readFileSync(resolve(workspace,file)))).map(([name])=>name);
 return{installedLock,nextLock,direct:direct.every(name=>trees.some(tree=>existsSync(join(tree,name,"package.json")))),patches};
}

/** 🧷️ What is out of date when the complete generation the root `node_modules` link leads into still holds everything the checkout's lock names, patch files included; nothing when it does not or cannot be read. */
export function presentInstallRemovalsV1(workspace:string):readonly string[]|undefined{
 try{
  const present=installed(workspace);
  return present?.direct&&!present.patches.length?lockRemovalsV1(present.installedLock,present.nextLock):undefined;
 }catch{return undefined;}
}

/** 🕰️ The names a complete generation holding every direct dependency lags behind the checkout in, packages and patches, sorted; nothing when the generation is missing or damaged. */
export function presentInstallDriftV1(workspace:string):readonly string[]|undefined{
 try{
  const present=installed(workspace);
  if(!present?.direct)return undefined;
  const before=parse(present.installedLock).packages??{},after=parse(present.nextLock).packages??{};
  const changed=[...new Set([...Object.keys(before),...Object.keys(after)])].filter(name=>!isDeepStrictEqual(before[name],after[name]));
  return[...new Set([...changed,...present.patches])].sort();
 }catch{return undefined;}
}

export type StandingV1=Readonly<{removed:readonly string[];freeBytes:number;floorBytes:number}>;
type RoomV1=(root:string)=>Promise<Readonly<{freeBytes:number;floorBytes:number}>>;

const diskRoom:RoomV1=async root=>{
 const{concurrentFreeBytesV1,concurrentFloorBytesV1}=await import("../🚦️concurrent/💾️storage/🟦️.ts");
 return{freeBytes:await concurrentFreeBytesV1(root),floorBytes:await concurrentFloorBytesV1(root,root)};
};

/** 🚧️ What a command may keep running on while the disk is below the floor: the packages no longer asked for, when the installed generation of every one of these scopes stands; nothing above the floor or when one of them does not. */
export async function standingBelowFloorV1(root:string,scopes:readonly string[],room:RoomV1=diskRoom,stands:(directory:string)=>readonly string[]|undefined=presentInstallRemovalsV1):Promise<StandingV1|undefined>{
 const{freeBytes,floorBytes}=await room(root);
 if(freeBytes>=floorBytes)return undefined;
 const removed=new Set<string>();
 for(const scope of scopes){const names=stands(scope==="."?root:join(root,scope));if(names===undefined)return undefined;for(const name of names)removed.add(name);}
 return{removed:[...removed].sort(),freeBytes,floorBytes};
}

/** 🗣️ The warning of a command that keeps running on the installed generation: what is out of date and the command that repairs it. */
export function standingWarningV1(command:string,standing:StandingV1,environment:Readonly<Record<string,string|undefined>>=process.env):string{
 const values:Record<string,string>={command,free:String(Math.floor(standing.freeBytes/1048576)),floor:String(Math.ceil(standing.floorBytes/1048576)),count:String(standing.removed.length),removed:standing.removed.slice(0,8).join(", ")};
 const language=resolveBuildHelpLanguageV1(registry.languages,[],environment);
 if(language!=="en"&&language!=="de")throw Error("Unsupported standing warning language");
 return Object.entries(values).reduce((text,[key,value])=>text.replaceAll(`{${key}}`,value),registry.labels[standing.removed.length?"dependenciesPresent":"dependenciesUnsealed"][language]);
}

/** 🐍️ Whether the checkout's Python environment, which no JavaScript generation holds, is there too. */
export const pythonStandsV1=(root:string):boolean=>!pythonEnvironmentMissingV1(root);
