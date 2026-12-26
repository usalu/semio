/** 🔎️ Static checks of staged changesets over the live tree, without a gate: every staged file parses, every relative import of a staged script resolves and every named value it imports is exported, staged JSON parses and validates against the schema beside it, `.d.mts` mirrors name the exports of their module.
 * Usage, from the checkout root: bun <this file> <stage>... (lowest first; each stage is seen over the live tree and the stages before it). */
import {existsSync,readdirSync,readFileSync} from "node:fs";
import {dirname,join,relative,resolve} from "node:path";
import {spawnSync} from "node:child_process";
import Ajv2020 from "ajv/dist/2020";
import Ajv from "ajv";

const root=process.cwd(),stages=process.argv.slice(2);
const walk=(folder:string):string[]=>readdirSync(folder,{withFileTypes:true}).flatMap(row=>row.isDirectory()?walk(join(folder,row.name)):row.name===".DS_Store"?[]:[join(folder,row.name)]);
const transpilers={ts:new Bun.Transpiler({loader:"ts"}),tsx:new Bun.Transpiler({loader:"tsx"}),js:new Bun.Transpiler({loader:"js"})},script=/\.(?:ts|tsx|mts|cts|mjs|cjs|js)$/u,layers:string[]=[],gone=new Set<string>();
const find=(path:string):string|undefined=>{for(const tree of [...layers].reverse()){const staged=join(tree,path);if(existsSync(staged))return staged;}const live=join(root,path);return !gone.has(path)&&existsSync(live)?live:undefined;};
const text=(path:string):string=>readFileSync(find(path)!,"utf8");
const code=(source:string):string=>source.replace(/\/\*[\s\S]*?\*\//gu,"").replace(/^\s*\/\/.*$/gmu,"");
const names=(path:string,seen=new Set<string>()):Set<string>=>{
 const found=new Set<string>();if(seen.has(path))return found;seen.add(path);
 const source=code(text(path)),declaration=path.replace(/\.mjs$/u,".d.mts");
 if(declaration!==path&&find(declaration))for(const name of names(declaration,seen))found.add(name);
 for(const match of source.matchAll(/^export\s+(?:declare\s+)?(?:async\s+)?(?:abstract\s+)?(?:const\s+enum|const|let|var|function\*?|class|type|interface|enum|namespace)\s+([\p{L}\p{N}_$]+)/gmu))found.add(match[1]!);
 for(const match of source.matchAll(/export\s+(?:type\s*)?\{([^}]*)\}/gu))for(const part of match[1]!.split(",")){const name=part.trim().replace(/^type\s+/u,"").split(/\s+as\s+/u).pop()!.trim();if(name)found.add(name);}
 for(const match of source.matchAll(/(?:^|[;}])\s*export\s+(?:const|let|var|function|class|type|interface)\s+([\p{L}\p{N}_$]+)/gmu))found.add(match[1]!);
 for(const match of source.matchAll(/export\s*\*\s*(?:as\s+([\p{L}\p{N}_$]+)\s+)?from\s*["'](\.[^"']+)["']/gu)){if(match[1])found.add(match[1]);else{const next=target(path,match[2]!);if(next)for(const name of names(next,seen))found.add(name);}}
 return found;
};
const target=(from:string,specifier:string):string|undefined=>{
 const bare=relative(root,resolve(root,dirname(from),specifier.split("?")[0]!));
 return [bare,bare+".ts",bare+".tsx",bare+".mjs",bare+".js",bare+".json",join(bare,"index.ts")].find(path=>find(path)!==undefined&&/\.[a-z]+$/u.test(path));
};
let problems=0;
const report=(stage:string,path:string,what:string):void=>{problems++;console.log(`  ${stage}: ${path.split("📚️library/").pop()}: ${what}`);};
for(const directory of stages){
 const stage=directory.split("/").pop()!,tree=join(directory,"tree");layers.push(tree);
 for(const path of JSON.parse(readFileSync(join(directory,"stage.json"),"utf8")).deletes??[])gone.add(path);
 const files=walk(tree).map(path=>relative(tree,path)),counts:Record<string,number>={};
 const count=(key:string):void=>{counts[key]=(counts[key]??0)+1;};
 for(const path of files){
  const source=readFileSync(join(tree,path),"utf8");
  if(script.test(path)){
   try{if(!/\.d\.[mc]?ts$/u.test(path)){transpilers[path.endsWith(".tsx")?"tsx":/ts$/u.test(path)?"ts":"js"].scan(source);count("script parsed");}}catch(error){report(stage,path,"does not parse: "+String(error).slice(0,200));continue;}
   const clean=code(source);
   for(const match of clean.replace(/`(?:\\[\s\S]|[^`\\])*`/gu,"``").matchAll(/(?:^\s*(?:import|export)\b[^"';]*?\bfrom\s*|^\s*import\s*|\bimport\(\s*)["'](\.{1,2}\/[^"'$]+)["']/gmu)){count("relative import");if(!target(path,match[1]!))report(stage,path,"import does not resolve: "+match[1]);}
   for(const match of clean.matchAll(/^\s*import\s+(type\s+)?(?:[\p{L}\p{N}_$]+\s*,\s*)?\{([^}]*)\}\s*from\s*["'](\.{1,2}\/[^"']+)["']/gmu)){
    const next=target(path,match[3]!);if(!next||!script.test(next))continue;
    const exported=names(next);
    for(const part of match[2]!.split(",")){const name=part.trim().replace(/^type\s+/u,"").split(/\s+as\s+/u)[0]!.trim();if(!name)continue;count("imported name");if(!exported.has(name))report(stage,path,`imports ${name}, not exported by ${next.split("📚️library/").pop()}`);}
   }
   if(path.endsWith(".d.mts")){const module=path.replace(/\.d\.mts$/u,".mjs");if(find(module)){count("mirror");const declared=names(path),made=names(module);for(const name of made)if(!declared.has(name))report(stage,path,"mirror lacks "+name);}}
  }else if(path.endsWith(".json")){
   try{JSON.parse(source);count("json parsed");}catch(error){report(stage,path,"does not parse: "+String(error));}
  }else if(path.endsWith(".py")){
   const run=spawnSync("python3",["-I","-c","import sys;compile(open(sys.argv[1],encoding='utf-8').read(),sys.argv[1],'exec')",join(tree,path)],{encoding:"utf8"});
   if(run.status)report(stage,path,"does not compile: "+run.stderr.slice(-200));else count("python parsed");
  }else if(path.endsWith(".rs")){
   const run=spawnSync("rustfmt",["--edition","2024","--emit","stdout"],{input:source,encoding:"utf8"});
   if(run.status)report(stage,path,"rustfmt cannot parse: "+run.stderr.slice(0,300));else count("rust parsed");
  }else count("not parsed ("+path.split(".").pop()+")");
 }
 const pairs=new Map<string,string>();
 for(const path of files){
  const folder=dirname(path),file=path.slice(folder.length+1);
  if(file==="🔣️.json"&&folder.endsWith("/🧬️schema")){const data=join(dirname(folder),"🔣️.json");if(find(data))pairs.set(data,path);}
  else if(file==="🔣️.json"){for(const schema of [join(folder,"🧬️schema/🔣️.json"),join(folder,"🧬️schema.json")])if(find(schema)){pairs.set(path,schema);break;}}
 }
 for(const [data,schemaPath] of pairs){
  const schema=JSON.parse(text(schemaPath)),value=JSON.parse(text(data));
  const keys=["type","properties","$ref","oneOf","anyOf","allOf","required"];
  if(!keys.some(key=>key in schema)){count("schema without a root shape (not validated)");console.log(`  (unvalidated) ${data.split("📚️library/").pop()}: its schema declares only definitions`);continue;}
  try{
   const Kind=String(schema.$schema??"").includes("2020")?Ajv2020:Ajv,ajv=new Kind({strict:false,allErrors:false,validateFormats:false}),validate=ajv.compile(schema);
   if(validate(value))count("json validated");else report(stage,data,"violates its schema: "+JSON.stringify(validate.errors?.slice(0,2)));
  }catch(error){report(stage,schemaPath,"schema does not compile: "+String(error).slice(0,200));}
 }
 console.log(stage,files.length,"files",JSON.stringify(counts));
}
console.log("problems",problems);
