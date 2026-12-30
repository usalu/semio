import {existsSync,realpathSync,statSync} from "node:fs";
import {basename,dirname,isAbsolute,join,normalize,relative,resolve,sep} from "node:path";
import {resolveModuleV1} from "../../../../../../../🔨️modules/⚙️runtime/🪶️portable/🧭️resolve/🟦️.ts";
import {landLiveTextV1} from "../📖️live-read/🟦️.ts";

/** 📄️ Source extensions considered by the landing resolver. */
export const LAND_SCRIPT_EXTENSIONS_V1=[".ts",".tsx",".mts",".cts",".mjs",".cjs",".js"];

/** 🧭️ The direct pathname of a literal relative specifier in the overlay. */
export function landSpecifierPathV1(directory:string,specifier:string):string{
 return normalize(join(directory,specifier.split("?")[0]!.split("#")[0]!));
}

/** 🧭️ The file a relative specifier names. Module mode also tries extension swaps, added extensions and index files. */
export function landResolveSpecifierV1(directory:string,specifier:string,mode:"module"|"exact"="module"):string|undefined{
 const base=landSpecifierPathV1(directory,specifier);
 if(existsSync(base)&&statSync(base).isFile())return base;
 if(mode==="exact")return undefined;
 const extension=/\.[^./]+$/u.exec(base)?.[0]??"",stem=extension?base.slice(0,-extension.length):base,swaps:Record<string,readonly string[]>={".js":[".ts",".tsx",".mts"],".mjs":[".mts",".ts"],".cjs":[".cts"],".jsx":[".tsx"]};
 const swapped=(swaps[extension]??[]).map(swap=>stem+swap).find(existsSync);
 if(swapped!==undefined)return swapped;
 const found=[...LAND_SCRIPT_EXTENSIONS_V1,".json",".d.ts",".d.mts"].flatMap(suffix=>[base+suffix,join(base,"index"+suffix)]).find(path=>existsSync(path)&&statSync(path).isFile());
 return found??(existsSync(base)?base:undefined);
}
type TsPathsV1=Readonly<{base:string;paths:Readonly<Record<string,readonly string[]>>}>;

const readJsoncV1=(file:string):Record<string,any>|undefined=>{
 try{return JSON.parse(landLiveTextV1(file).replace(/"(?:\\.|[^"\\])*"|\/\/[^\n]*|\/\*[\s\S]*?\*\//gu,part=>part.startsWith('"')?part:"").replace(/,(\s*[}\]])/gu,"$1"));}catch{return undefined;}
};

const tsPathsV1=(file:string,depth:number=0):TsPathsV1|undefined=>{
 const config=depth>8?undefined:readJsoncV1(file);
 if(config===undefined)return undefined;
 const options=config.compilerOptions??{},here=dirname(file);
 if(options.paths!==null&&typeof options.paths==="object")return {base:resolve(here,typeof options.baseUrl==="string"?options.baseUrl:"."),paths:options.paths};
 return typeof config.extends==="string"&&config.extends.startsWith(".")?tsPathsV1(resolve(here,config.extends.endsWith(".json")?config.extends:config.extends+".json"),depth+1):undefined;
};

/** 📦️ The module a bare specifier names, through the resolution the repo itself uses: the `paths` aliases of the nearest `tsconfig.json` (following `extends`) first, then the package resolution of the portable runtime (workspace packages linked into `node_modules`, with their `exports`). Only files inside one of the roots and outside `node_modules` count (a registry package is covered by its locked version, not by its files); `undefined` for anything else, never throws. */
export function landBareResolverV1(roots:readonly string[]):(importer:string,specifier:string)=>string|undefined{
 const real=roots.map(root=>{try{return realpathSync(root);}catch{return resolve(root);}}),aliases=new Map<string,TsPathsV1|null>();
 const inside=(path:string):boolean=>real.some(root=>{const part=relative(root,path);return part!==""&&!part.startsWith("..")&&!isAbsolute(part)&&!part.split(sep).includes("node_modules");});
 const rerooted=(path:string):readonly string[]=>real.flatMap(from=>{const part=relative(from,path);return part===""||part.startsWith("..")||isAbsolute(part)?[]:real.filter(to=>to!==from).map(to=>resolve(to,part));});
 const configured=(directory:string):TsPathsV1|undefined=>{
  if(!real.some(root=>directory===root||directory.startsWith(root+sep)))return undefined;
  if(!aliases.has(directory)){
   const file=resolve(directory,"tsconfig.json");
   aliases.set(directory,(existsSync(file)?tsPathsV1(file):undefined)??null);
  }
  return aliases.get(directory)??configured(dirname(directory));
 };
 return (importer,specifier)=>{
  if(specifier===""||specifier.startsWith(".")||isAbsolute(specifier)||/^[a-z][a-z0-9+.-]*:/iu.test(specifier))return undefined;
  const directory=(()=>{try{return realpathSync(dirname(importer));}catch{return dirname(importer);}})(),config=configured(directory);
  if(config!==undefined){
   let best:{targets:readonly string[];capture:string;length:number}|undefined;
   for(const [pattern,targets] of Object.entries(config.paths)){
    const star=pattern.indexOf("*");
    if(star<0?pattern!==specifier:!(specifier.startsWith(pattern.slice(0,star))&&specifier.endsWith(pattern.slice(star+1))&&specifier.length>=pattern.length-1))continue;
    if(best===undefined||(star<0?pattern.length+1:star)>best.length)best={targets,capture:star<0?"":specifier.slice(star,specifier.length-(pattern.length-star-1)),length:star<0?pattern.length+1:star};
   }
   for(const target of best?.targets??[]){
    const candidate=resolve(config.base,target.replace("*",best!.capture));
    for(const option of [candidate,...rerooted(candidate)]){const found=landResolveSpecifierV1(dirname(option),"./"+basename(option));if(found!==undefined&&inside(found))return found;}
   }
   if(best!==undefined)return undefined;
  }
  for(const from of [directory,...rerooted(directory)])try{const found=resolveModuleV1(specifier,from);if(inside(found))return found;}catch{}
  return undefined;
 };
}

