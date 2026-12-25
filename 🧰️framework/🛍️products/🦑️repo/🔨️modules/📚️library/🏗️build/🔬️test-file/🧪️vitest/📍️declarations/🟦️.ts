/** 🗒️ Vitest project declarations read from project files alone, without loading Vitest, so build snapshots may depend on them. */
import {existsSync,readFileSync} from "node:fs";
import {posix as unix,relative,resolve,sep} from "node:path";
import {refuseTestFileV1} from "../../📖️texts/🟦️.ts";
import type {TestFilePolicyV1} from "../../🟦️.ts";
import type {TestFileEnvironmentV1} from "../../🧭️runner/🟦️.ts";
/** 🧭️ The Vitest config that owns one test file: its project root, config file and environment. Declared here so build snapshots depend on no Vitest runtime module. */
export type TestFileVitestOwnerV1=Readonly<{root:string;config:string;environment:TestFileEnvironmentV1}>;

const placeholder="{projectRoot}/",posix=(path:string)=>path.split(sep).join("/");

type ExactSelectionV1=Readonly<{environment:TestFileEnvironmentV1;files:ReadonlySet<string>}>;
type DeclarationV1=Readonly<{project:string;configs:readonly string[];exact?:ReadonlyMap<string,ExactSelectionV1>}>;
/** 🗂️ Project declarations observed during one selection. */
export type VitestDeclarationCacheV1=Map<string,DeclarationV1|null>;

/** 📍️ Lists the projects that declare Vitest configs and may own a file, nearest first: at each directory from the file upward the project sitting there and the project at each declared location below it (a module whose TypeScript package holds the config of the tests beside the module tree), then, walking upward again, the project at each declared target location (a product whose React or other target package holds the config of tests that lie outside the target), so a target project never takes a file from a package project, each with its declared configs (project-relative). A project that declares none is not listed.
 * @see ../../../../🧬️schema/📋️project/🔣️.json */
export function testFileVitestDeclarationsV1(root:string,file:string,rules:Pick<TestFilePolicyV1,"vitest">,cache:VitestDeclarationCacheV1=new Map(),foreign:boolean=true):readonly DeclarationV1[]{
 const found:DeclarationV1[]=[],visited=new Set<string>();
 const declare=(project:string)=>{
  if(visited.has(project))return;
  visited.add(project);
  if(cache.has(project)){const cached=cache.get(project);if(cached)found.push(cached);return;}
  const path=resolve(root,project,rules.vitest.projectFile);
  if(!existsSync(path)){cache.set(project,null);return;}
  let declared:unknown;
  try{declared=(JSON.parse(readFileSync(path,"utf8")) as {metadata?:{semio?:Record<string,unknown>}}).metadata?.semio?.[rules.vitest.declaration];}catch(error){throw refuseTestFileV1("invalid","vitest.project-invalid",{project:posix(relative(root,path)),reason:testFileVitestReasonV1(error)});}
  if(!Array.isArray(declared)||!declared.length){cache.set(project,null);return;}
  const configs:string[]=[],exact=new Map<string,ExactSelectionV1>();
  for(const entry of declared){
   const raw=typeof entry==="string"?entry:entry?.config;
   const config=typeof raw==="string"?raw.replace(placeholder,""):undefined;
   if(typeof config!=="string"||!config||configs.includes(config))throw refuseTestFileV1("invalid","vitest.project-invalid",{project:posix(relative(root,path)),reason:"vitestConfigs"});
   configs.push(config);
   if(typeof entry==="string")continue;
   if(!["node","jsdom","happy-dom"].includes(entry.environment)||!Array.isArray(entry.files)||!entry.files.length||!entry.files.every((file:unknown)=>typeof file==="string"&&file.length>0&&!unix.isAbsolute(file)&&!/[?*{}\[\]\\]/u.test(file)))throw refuseTestFileV1("invalid","vitest.project-invalid",{project:posix(relative(root,path)),reason:"vitestConfigs"});
   exact.set(config,{environment:entry.environment==="node"?"node":"dom",files:new Set(entry.files.map((file:string)=>unix.normalize(unix.join(project,file))))});
  }
  const declaration={project,configs:Object.freeze(configs),...(exact.size?{exact}:{})};
  cache.set(project,declaration);found.push(declaration);
 };
 for(const locations of [rules.vitest.projectLocations,rules.vitest.targetLocations])for(let directory=unix.dirname(file);;directory=unix.dirname(directory)){
  for(const location of locations)declare(unix.normalize(unix.join(directory,location)));
  if(directory==="."||directory==="/")break;
 }
 if(foreign)for(const project of (rules.vitest as {foreignProjects?:readonly string[]}).foreignProjects??[])declare(unix.normalize(project));
 return Object.freeze(found);
}

/** 🧪️ Finds ownership proved by explicit file declarations before an executable config needs evaluation. */
export function exactTestFileVitestOwnerV1(root:string,file:string,rules:Pick<TestFilePolicyV1,"vitest">,cache:VitestDeclarationCacheV1):TestFileVitestOwnerV1|undefined{
 for(const declaration of testFileVitestDeclarationsV1(root,file,rules,cache))for(const config of declaration.configs){
  const exact=declaration.exact?.get(config);
  if(!exact)return undefined;
  if(!existsSync(resolve(root,declaration.project,config)))throw refuseTestFileV1("invalid","vitest.config-missing",{project:declaration.project,config});
  if(exact.files.has(file))return {root:declaration.project,config,environment:exact.environment};
 }
 return undefined;
}

/** 🔎️ The first line of a refusal and of each cause beneath it (`a <- b`), so a loader that wraps the real fault still names it. */
export function testFileVitestReasonV1(error:unknown):string{
 const lines:string[]=[];
 for(let current=error,depth=0;current!==undefined&&current!==null&&depth<4;depth++){
  lines.push(String(current instanceof Error?current.message:current).split("\n",1)[0]!);
  current=current instanceof Error?current.cause:undefined;
 }
 return lines.join(" <- ").slice(0,600);
}
