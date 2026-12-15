import {existsSync,readdirSync,readFileSync} from "node:fs";
import {dirname,join,resolve} from "node:path";
import {TranspilerV1} from "../../../../../../../🔨️modules/⚙️runtime/🔬️source/🟦️.ts";
import {optionalModuleSpecifiersV1} from "../../🧮️task-model/🔎️module-references/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

const P=schema.definitions.Policy.const,T=schema.definitions.Texts.const;
const IMPORT=/(?:\bfrom\s*|\bimport\s*\(\s*|\bimport\s+)["'](\.{1,2}\/[^"']+)["']/gu;

/** 🧱️ One module file of the cut that cannot be used: the file and what is wrong with it. */
export type ModuleCutRowV1=Readonly<{path:string;reason:"moving"|"unresolved"|"inconsistent";import?:string}>;

function filesV1(root:string,directory:string,found:string[]):void{
  let entries;try{entries=readdirSync(join(root,directory),{withFileTypes:true});}catch{return;}
  for(const entry of entries){
    const path=directory+"/"+entry.name;
    if(entry.isDirectory()){if(!P.skipped.includes(entry.name))filesV1(root,path,found);continue;}
    if(entry.isFile()&&P.extensions.some(extension=>entry.name.endsWith(extension)))found.push(path);
  }
}

/** 🧱️ The module files of the build library and the graph in a cut, as paths relative to its root. */
export function moduleFilesOfCutV1(snapshotRoot:string):string[]{
  const found:string[]=[];
  for(const directory of P.directories)filesV1(snapshotRoot,directory,found);
  return found;
}

let transpiler:TranspilerV1|undefined;

/** 🔗️ The relative import specifiers of one source text whose target `exists` does not know. The imports come from the tokenizer of the runtime (template texts, literal names and comments are not imports); a text the tokenizer cannot read falls back to the pattern. `exists` receives the target as a slash path relative to the root of the cut.
 * @see ./🧪️tests/🟦️.ts */
export function unresolvedImportsOfSourceV1(path:string,text:string,exists:(target:string)=>boolean):string[]{
  let specs:string[];
  try{transpiler??=new TranspilerV1({loader:"ts"});specs=transpiler.scanImports(text).map(record=>record.path);}
  catch{specs=[...text.matchAll(IMPORT)].map(hit=>hit[1]!);}
  const rows:string[]=[],directory=dirname(path),optional=optionalModuleSpecifiersV1(text);
  for(const spec of specs){
    if(!/^\.{1,2}\//u.test(spec)||optional.has(spec))continue;
    const target=join(directory,spec).split("\\").join("/");
    if(!exists(target)&&!rows.includes(spec))rows.push(spec);
  }
  return rows;
}

/** 🔗️ The relative imports of the module files of a cut whose target file the cut lacks (a half-written peer edit: the importer arrived, the imported file did not), bounded. */
export function unresolvedImportsOfCutV1(snapshotRoot:string,files:readonly string[]=moduleFilesOfCutV1(snapshotRoot)):ModuleCutRowV1[]{
  const rows:ModuleCutRowV1[]=[];
  for(const file of files){
    let text:string;try{text=readFileSync(join(snapshotRoot,file),"utf8");}catch{continue;}
    for(const spec of unresolvedImportsOfSourceV1(file,text,target=>existsSync(resolve(snapshotRoot,target)))){
      rows.push({path:file,reason:"unresolved",import:spec});if(rows.length>=P.maximumRows)return rows;
    }
  }
  return rows;
}

const fill=(template:string,values:Readonly<Record<string,string|number>>)=>template.replace(/\{(\w+)\}/gu,(_,name:string)=>String(values[name]));
const reasonText=(row:ModuleCutRowV1,language:"en"|"de")=>fill(T.reasons[row.reason][language],{import:row.import??""});

/** 🧱️ Waits, bounded, until the cut of the build library and the graph is settled: no module of the cut written within the quiet window of the promotion policy (`moduleNewestChangeV1` of the live tree) and no relative import the cut lacks; every unsettled check asks `reacquire` for a fresh cut. A cut whose modules are still moving after `maximumWaitMilliseconds` is pinned as it is (a consistent cut is the best state under churn; going live would chase every peer edit); a cut still lacking an import or torn is the typed refusal `BUILD_SNAPSHOT_MODULE_UNSETTLED` in English and German naming the file.
 * @see ../../🏛️sealed/📤️promotion/🟦️.ts `moduleNewestChangeV1`
 * @see ./🧪️tests/🟦️.ts */
export async function settleModuleCutV1<R extends Readonly<{liveRoot:string;snapshotRoot:string}>>(input:{
  readonly receipt:R;
  readonly reacquire:()=>Promise<R|undefined>;
  readonly newestChange:(liveRoot:string,files:readonly string[])=>{atMs:number;path:string};
  readonly quietMilliseconds?:number;
  readonly inconsistent?:(receipt:R)=>string|undefined;
  readonly now?:()=>number;
  readonly sleep?:(milliseconds:number)=>Promise<void>;
  readonly say?:(line:string)=>void;
  readonly signal?:AbortSignal;
}):Promise<R>{
  const now=input.now??Date.now,sleep=input.sleep??(milliseconds=>new Promise<void>(accept=>setTimeout(accept,milliseconds))),started=now();
  let receipt=input.receipt;
  for(;;){
    input.signal?.throwIfAborted();
    const files=moduleFilesOfCutV1(receipt.snapshotRoot),newest=input.newestChange(receipt.liveRoot,files);
    const rows:ModuleCutRowV1[]=unresolvedImportsOfCutV1(receipt.snapshotRoot,files);
    if(now()-newest.atMs<(input.quietMilliseconds??P.quietMilliseconds))rows.unshift({path:newest.path,reason:"moving"});
    const torn=input.inconsistent?.(receipt);
    if(torn!==undefined)rows.unshift({path:torn,reason:"inconsistent"});
    if(rows.length===0)return receipt;
    const first=rows[0]!,elapsed=now()-started;
    if(elapsed>=P.maximumWaitMilliseconds&&rows.every(row=>row.reason==="moving")){
      const values={seconds:Math.round(elapsed/1000),path:first.path};
      input.say?.(fill(T.pinned.en,values)+" / "+fill(T.pinned.de,values));
      return receipt;
    }
    if(elapsed>=P.maximumWaitMilliseconds){
      const values={seconds:Math.round(elapsed/1000),path:first.path};
      throw Object.assign(new Error(fill(T.refused.en,{...values,reason:reasonText(first,"en")})+" / "+fill(T.refused.de,{...values,reason:reasonText(first,"de")})),{code:P.code,path:first.path,rows});
    }
    input.say?.(fill(T.waiting.en,{reason:reasonText(first,"en"),path:first.path})+" / "+fill(T.waiting.de,{reason:reasonText(first,"de"),path:first.path}));
    await sleep(P.pauseMilliseconds);
    receipt=(await input.reacquire())??receipt;
  }
}
