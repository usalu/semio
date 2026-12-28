import {createHash} from "node:crypto";
import {copyFile,mkdir,readFile,writeFile} from "node:fs/promises";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
import {inputManifestV1,keepInputProductV1,lookupInputProductV1,type InputManifestV1} from "../../♻️input-store/🟦️.ts";

/** 📜️ The package description a wasm build writes beside its files; this module is the only builder code whose own text is an input of the built package. */
export const wasmPackageManifestTextV1=(pkg:Readonly<{version?:string;sideEffects?:readonly string[];files:readonly string[]}>,owner:Readonly<{version:1;sourceOwner:string;mode:"prototype"|"release"}>,snippets:readonly string[]):string=>
 `${JSON.stringify({type:"module",version:pkg.version??"0.1.0",sideEffects:pkg.sideEffects??["./snippets/*"],...pkg,semioWasmOwner:owner,files:[...new Set([...pkg.files,...snippets])]},null,2)}\n`;

const LANE=/^build\.(?:build-dir|target-dir)=/u;
const SHAPING=/^(?:RUSTFLAGS|CARGO_ENCODED_RUSTFLAGS|CARGO_BUILD_RUSTFLAGS|CARGO_PROFILE_.+|CARGO_TARGET_WASM32_.+_RUSTFLAGS|WASM_BINDGEN_.+|RUSTC_BOOTSTRAP)$/u;

/** 🧹️ The compiler arguments that shape the output: where the lane keeps its build files is left out. */
export function wasmShapingArgumentsV1(args:readonly string[]):readonly string[]{
 const out:string[]=[];
 for(let at=0;at<args.length;at++){
  const one=args[at]!;
  if((one==="--config"&&LANE.test(args[at+1]??""))||one==="--target-dir"){at++;continue;}
  if(one.startsWith("--target-dir=")||one.startsWith("--config=")&&LANE.test(one.slice(9)))continue;
  out.push(one);
 }
 return out;
}

export type WasmRecipeV1=Readonly<{root:string;sourceOwner:string;mode:"prototype"|"release";wasmBaseName:string;pkg:unknown;threads:boolean;arguments:readonly string[];environment:Readonly<Record<string,string|undefined>>;commands:readonly (readonly string[])[];tools:Readonly<Record<string,string>>;sources:Iterable<Readonly<{path:string;digest:string}>>}>;

const file=async(path:string):Promise<string>=>{try{return createHash("sha256").update(await readFile(path)).digest("hex");}catch{return path;}};

/** 🧾️ The inputs of one wasm package: the admitted sources, the shaping arguments and environment, the content of every tool and the writer of this module. */
export async function wasmInputManifestV1(recipe:WasmRecipeV1):Promise<InputManifestV1>{
 const tools:Record<string,string>={};
 for(const [name,path] of Object.entries(recipe.tools))tools["tool "+name]=await file(path);
 const commands=await Promise.all(recipe.commands.map(async command=>(await Promise.all(command.map(file))).join(" ")));
 const manifest=await inputManifestV1({root:recipe.root,product:{kind:"wasm-web",owner:recipe.sourceOwner,mode:recipe.mode,name:recipe.wasmBaseName},sources:recipe.sources,facts:{
  ...tools,
  arguments:JSON.stringify(wasmShapingArgumentsV1(recipe.arguments)),
  environment:JSON.stringify(Object.entries(recipe.environment).filter(([name,value])=>SHAPING.test(name)&&value!==undefined).sort(([a],[b])=>a<b?-1:1)),
  commands:JSON.stringify(commands),
  package:JSON.stringify(recipe.pkg),
  threads:String(recipe.threads),
  host:`${process.platform}-${process.arch}`,
  writer:await file(fileURLToPath(import.meta.url)),
 }});
 const scripted=await wasmBuildScriptsV1(recipe.root,manifest);
 if(scripted.length)throw Error(`what the build script of ${scripted.join(", ")} reads is not known`);
 return manifest;
}

const SCRIPT=/^build[ \t]*=[ \t]*"/mu,UNSCRIPTED=/^build[ \t]*=[ \t]*false/mu;

/** 📜️ The packages inside the source root that run a build script: what it reads is no admitted source, so their packages are never reused. */
export async function wasmBuildScriptsV1(root:string,manifest:InputManifestV1):Promise<readonly string[]>{
 const found:string[]=[];
 for(const {path} of manifest.files){
  if(!path.endsWith("Cargo.toml"))continue;
  const text=await readFile(join(root,path),"utf8"),name=/^\[package\][^[]*?^name[ \t]*=[ \t]*"([^"]+)"/mu.exec(text)?.[1];
  if(name===undefined||UNSCRIPTED.test(text))continue;
  if(SCRIPT.test(text)||await readFile(join(root,dirname(path),"build.rs")).then(()=>true,()=>false))found.push(name);
 }
 return found.sort();
}

/** ♻️ Puts a stored package with these inputs into `directory`; otherwise says why it has to be built, naming the first input that differs. */
export async function reuseWasmPackageV1(store:string,manifest:InputManifestV1,directory:string):Promise<Readonly<{hit:true;key:string;proven:number}|{hit:false;why:string}>>{
 const found=await lookupInputProductV1(store,manifest);
 if(!found.hit)return {hit:false,why:found.name===undefined?found.reason:`${found.reason}: ${found.name}`};
 for(const [name,path] of found.files){const target=join(directory,name);await mkdir(dirname(target),{recursive:true});await copyFile(path,target);}
 return {hit:true,key:found.key,proven:Number(found.meta.proven??0)};
}

/** 📤️ Stores the files of a finished package under its inputs. */
export const keepWasmPackageV1=(store:string,manifest:InputManifestV1,files:ReadonlyMap<string,string>,proven:number):Promise<string>=>keepInputProductV1(store,manifest,files,{proven});

/** ✍️ Writes the package description of a finished build. */
export const writeWasmPackageManifestV1=(directory:string,...input:Parameters<typeof wasmPackageManifestTextV1>):Promise<void>=>writeFile(join(directory,"package.json"),wasmPackageManifestTextV1(...input),"utf8");
