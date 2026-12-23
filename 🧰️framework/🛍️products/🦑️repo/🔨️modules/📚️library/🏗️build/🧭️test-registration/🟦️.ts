import {existsSync,readFileSync,readdirSync,statSync} from "node:fs";
import {dirname,join,normalize,relative,sep} from "node:path";

/** 🧭️ A Rust test file is reachable when a Cargo target of its package reaches it through `mod x;` (with `#[path]` and the mod-rs rules) or `include!`, or when it is the adapter of a test case below an owner a `📋️project.json` target declares in `metadata.semio.testCaseOwners` (the test platform generates its host); this finds the files below a `🧪️tests` directory (never below `🧫️fixtures`) that no target reaches: they compile nowhere and their tests never run. Independent twin: `🐍️.py`; law: `🧪️tests/🟦️.ts`.
 * @see ../🗂️suites/🔣️.json */
export type RustTestRegistrationV1=Readonly<{candidates:number;orphans:readonly string[]}>;

const SKIP=new Set([".git",".cache","node_modules","target",".\u{1F9EC}semio"]),TESTS="\u{1F9EA}\uFE0Ftests",FIXTURES="\u{1F9EB}\uFE0Ffixtures",PROJECT="\u{1F4CB}\uFE0Fproject.json",FEATURE="\u{1F952}\uFE0F.feature",ADAPTER="\u{1F980}\uFE0F.rs";
const modPattern=/(?:^|\n)\s*((?:#\[[^\]]*\]\s*)*)(?:pub(?:\([^)]*\))?\s+)?mod\s+(\w+)\s*;/gu,includePattern=/include!\(\s*"([^"]+)"\s*\)/gu,pathPattern=/#\[path\s*=\s*"([^"]+)"\s*\]/u;

function sectionsOfManifestV1(text:string):{section:string;path?:string}[]{
 const rows:{section:string;path?:string}[]=[];let current:{section:string;path?:string}|undefined;
 for(const line of text.split("\n")){
  const header=/^\s*\[\[?([^\]]+)\]\]?\s*$/u.exec(line);
  if(header){current={section:header[1]!.trim()};rows.push(current);continue;}
  const path=/^\s*path\s*=\s*"([^"]*)"/u.exec(line);
  if(path&&current)current.path=path[1];
 }
 return rows;
}

/** 🔍️ Finds the Rust test files that no Cargo target of the tree reaches. */
export function rustTestRegistrationV1(root:string):RustTestRegistrationV1{
 const manifests:string[]=[],projects:string[]=[],candidates:string[]=[];
 const visit=(directory:string,segments:readonly string[])=>{
  let entries:import("node:fs").Dirent[];
  try{entries=readdirSync(directory,{withFileTypes:true});}catch{return;}
  const inside=segments.includes(TESTS)&&!segments.includes(FIXTURES);
  for(const entry of entries){
   const path=join(directory,entry.name);
   if(entry.isDirectory()){if(!SKIP.has(entry.name)&&!entry.name.startsWith(".lv"))visit(path,[...segments,entry.name]);}
   else if(entry.isFile()||entry.isSymbolicLink()){
    if(entry.name==="Cargo.toml")manifests.push(path);
    if(entry.name===PROJECT)projects.push(path);
    if(inside&&entry.name.endsWith(".rs"))candidates.push(path);
   }
  }
 };
 visit(root,[]);
 const roots=new Set<string>();
 for(const manifest of manifests){
  const text=readFileSync(manifest,"utf8");
  if(!text.includes("[package]"))continue;
  const base=dirname(manifest);
  for(const row of sectionsOfManifestV1(text))if(["lib","test","bin","example","bench"].includes(row.section)&&row.path!==undefined)roots.add(normalize(join(base,row.path)));
  for(const name of ["build.rs",join("src","lib.rs"),join("src","main.rs")])if(existsSync(join(base,name)))roots.add(join(base,name));
  const tests=join(base,"tests");
  if(existsSync(tests)&&statSync(tests).isDirectory())for(const name of readdirSync(tests))if(name.endsWith(".rs"))roots.add(join(tests,name));
 }
 const seen=new Set<string>();
 const walk=(file:string,modRs:boolean)=>{
  file=normalize(file);
  if(seen.has(file)||!existsSync(file)||!statSync(file).isFile())return;
  seen.add(file);
  const text=readFileSync(file,"utf8"),directory=dirname(file),stem=file.slice(directory.length+1).replace(/\.rs$/u,"");
  for(const match of text.matchAll(modPattern)){
   const[,attributes="",name=""]=match,renamed=pathPattern.exec(attributes);
   if(renamed){walk(join(directory,renamed[1]!),true);continue;}
   const base=modRs||stem==="mod"?directory:join(directory,stem);
   walk(join(base,name+".rs"),false);walk(join(base,name,"mod.rs"),true);
  }
  for(const match of text.matchAll(includePattern))walk(join(directory,match[1]!),true);
 };
 for(const project of projects){
  const targets=(JSON.parse(readFileSync(project,"utf8")) as {targets?:Record<string,{metadata?:{semio?:{testCaseOwners?:string[]}}}>}).targets??{};
  for(const owner of Object.values(targets).flatMap(target=>target.metadata?.semio?.testCaseOwners??[])){
   const cases=join(root,owner,TESTS);
   if(existsSync(cases))for(const name of readdirSync(cases))if(existsSync(join(cases,name,FEATURE)))roots.add(join(cases,name,ADAPTER));
  }
 }
 for(const path of roots)walk(path,true);
 const orphans=candidates.filter(path=>!seen.has(normalize(path))).map(path=>relative(root,path).split(sep).join("/")).sort();
 return{candidates:candidates.length,orphans};
}
