/** 🚪️ Which files the compiler loaded for a copy, read from its own build records: those of the copy, those of live although it judged the copy, those of live the stage changes (there it read live's text), and those seen twice, once in the copy and once on live: their types do not fit themselves, so errors arise that are none and real ones can hide. A record names files relative to its folder, which macOS reaches as /var and as /private/var; a name that leads nowhere from either is counted as unknown, except a bare `lib.….d.ts`: that is one of the compiler's own library files, which it names without a folder. Names are compared without case, as the compiler writes them on this volume. Packages from outside are not counted.
 * @see https://www.typescriptlang.org/tsconfig/#tsBuildInfoFile */
import {existsSync,readdirSync,readFileSync,realpathSync} from "node:fs";
import {dirname,join,resolve} from "node:path";

export type Loaded=Readonly<{records:number;loaded:number;builtIn:number;unknown:number;fromLive:ReadonlySet<string>;missed:ReadonlySet<string>;twice:ReadonlySet<string>}>;
const same=(path:string):string=>path.normalize("NFC").toLowerCase();

export function loadedFiles(cache:string,copy:string,live:string,changed:readonly string[]):Loaded{
 const homes={live:same(realpathSync(live))+"/",copy:same(realpathSync(copy))+"/"},stage=new Set(changed.map(same)),fromLive=new Set<string>(),own=new Set<string>();
 let records=0,loaded=0,builtIn=0,unknown=0;
 for(const name of readdirSync(cache,{recursive:true}) as string[]){
  if(!name.endsWith(".tsbuildinfo"))continue;
  records++;
  const at=join(cache,name),names=(JSON.parse(readFileSync(at,"utf8")) as {fileNames?:string[]}).fileNames??[];
  loaded+=names.length;
  for(const file of names){
   if(/^lib(?:\.[a-z0-9]+)*\.d\.ts$/u.test(file)){builtIn++;continue;}
   const path=[resolve(dirname(at),file),resolve(dirname(realpathSync(at)),file)].find(candidate=>existsSync(candidate));
   if(path===undefined){unknown++;continue;}
   const real=same(realpathSync(path));
   if(real.includes("/node_modules/"))continue;
   if(real.startsWith(homes.copy))own.add(real.slice(homes.copy.length));
   else if(real.startsWith(homes.live))fromLive.add(real.slice(homes.live.length));
  }
 }
 return {records,loaded,builtIn,unknown,fromLive,missed:new Set([...fromLive].filter(file=>stage.has(file))),twice:new Set([...fromLive].filter(file=>own.has(file)))};
}

/** ⚖️ Why the check gives no verdict, or nothing when what the compiler read allows one. */
export function noVerdict(read:Loaded,changed:number):string|undefined{
 if(read.records===0)return "the compiler left no build record, so it is not known what it read";
 if(changed===0)return "the list of the changed files is missing";
 if(read.missed.size>0)return "the compiler read live's text of "+[...read.missed].slice(0,5).join(", ");
 if(read.twice.size>0)return `${read.twice.size} files were seen twice, in the copy and on live, so their types do not fit themselves: `+[...read.twice].slice(0,5).join(", ");
 if(read.unknown>0)return read.unknown+" loaded files could not be found again";
 return undefined;
}

/** ✂️ The text of an error as far as two folders give the same: the compiler writes the absolute path of a module into `import("…")` and cuts long texts after a number of characters, so the same error reads differently in a copy whose path is longer. A path is taken out, and a text cut inside or after it ends there; where nothing but the closing quote follows, a cut text equals the whole one (1 January: one side cut, the other not, counted as one new and one gone). */
export const sameText=(message:string):string=>message.replaceAll(/import\("[^"]*"\)[^'"]*\.\.\.(?=['"]?\.?$)/gu,'import(…)...').replaceAll(/import\("[^"]*"\)/gu,"import(…)").replace(/import\("[^"]*\.\.\./u,"import(…)...").replace(/import\(…\)\.\.\.(?=['"]?\.?$)/u,"import(…)");
