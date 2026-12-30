import{existsSync,lstatSync,readdirSync,readFileSync,realpathSync}from"node:fs";
import{dirname,join,resolve}from"node:path";
import{isDeepStrictEqual}from"node:util";

type Lock=Readonly<{lockfileVersion?:number;workspaces?:Record<string,Record<string,unknown>>;packages?:Record<string,unknown>;patchedDependencies?:Record<string,string>;trustedDependencies?:string[];overrides?:unknown}>;
const SECTIONS=["dependencies","devDependencies","optionalDependencies","peerDependencies"]as const;

const parse=(text:string):Lock=>JSON.parse(text.replace(/("(?:[^"\\]|\\.)*")|,(?=\s*[}\]])/gu,(_,quoted:string|undefined)=>quoted??""));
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

/** 🧷️ What is out of date when the complete generation the root `node_modules` link leads into still holds everything the checkout's lock names, patch files included; nothing when it does not or cannot be read. */
export function presentInstallRemovalsV1(workspace:string):readonly string[]|undefined{
 try{
  const link=join(workspace,"node_modules");
  if(!lstatSync(link).isSymbolicLink())return undefined;
  const stage=dirname(realpathSync(link));
  if(!existsSync(join(stage,"bindings.json")))return undefined;
  const nextText=readFileSync(join(workspace,"bun.lock"),"utf8"),removed=lockRemovalsV1(readFileSync(join(stage,"bun.lock"),"utf8"),nextText);
  if(removed===undefined)return undefined;
  const members=existsSync(join(stage,"w"))?readdirSync(join(stage,"w")).map(name=>join(stage,"w",name,"node_modules")):[],trees=[join(stage,"node_modules"),...members];
  const direct=Object.values(parse(nextText).workspaces??{}).flatMap(row=>["dependencies","devDependencies"].flatMap(section=>Object.keys((row[section]??{})as object)));
  if(!direct.every(name=>trees.some(tree=>existsSync(join(tree,name,"package.json")))))return undefined;
  const patches=(root:string):Record<string,string>=>JSON.parse(readFileSync(join(root,"package.json"),"utf8")).patchedDependencies??{},staged=patches(stage);
  return Object.entries(patches(workspace)).every(([name,file])=>staged[name]!==undefined&&readFileSync(resolve(stage,staged[name]!)).equals(readFileSync(resolve(workspace,file))))?removed:undefined;
 }catch{return undefined;}
}
