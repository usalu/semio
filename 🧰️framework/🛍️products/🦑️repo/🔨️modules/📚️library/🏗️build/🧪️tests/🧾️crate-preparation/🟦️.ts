/** 🧾️ Every Rust crate whose Nx project declares a generated output also declares that generator as its Cargo preparation, so native builds run it before sources are read. */
import {expect,test} from "bun:test";
import {existsSync,readFileSync,readdirSync} from "node:fs";
import {dirname,join,relative,sep} from "node:path";
import TOML from "@iarna/toml";
import {findWorkspaceRoot} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import fixture from "./🧫️fixtures/🔣️.json";

const root=findWorkspaceRoot(import.meta.dir);
const rule=fixture.rule;
type Verdict=(typeof rule.verdicts)[number];
type Target={outputs?:string[];options?:{command?:unknown}};

function parseCargo(text:string):Record<string,any>{const parsed=Bun.TOML.parse(text);expect(parsed).toEqual(TOML.parse(text));return parsed;}
function declaredPreparation(cargo:Record<string,any>):{script:string;command:string[]}|undefined{return rule.preparationPath.reduce((node:any,key:string)=>node?.[key],cargo);}
function expectedGenerator(command:unknown):{script:string;args:string[]}|null{if(typeof command!=="string"||!command.startsWith(rule.commandPrefix))return null;const[script,...args]=command.slice(rule.commandPrefix.length).split(" ");return{script,args};}
const rustReference=new RegExp(rule.rustReferencePattern,"u");
function preparationVerdictV1(target:Target,readCargo:()=>Record<string,any>,rustConsumes:()=>boolean):Verdict{
 if(!(target.outputs??[]).some(output=>output.includes(rule.generatedOutputMarker))||!rustConsumes())return "ignored";
 const declared=declaredPreparation(readCargo());if(!declared)return "missing";
 const expected=expectedGenerator(target.options?.command);
 if(!expected||declared.script!==expected.script||JSON.stringify(declared.command)!==JSON.stringify(expected.args))return "mismatch";
 return "pass";
}
function rustSourcesReferenceGenerated(directory:string):boolean{
 for(const entry of readdirSync(directory,{withFileTypes:true})){
  if(entry.name.startsWith(".")||entry.name==="node_modules"||entry.name==="target"||entry.name===rule.generatedOutputMarker)continue;
  const path=join(directory,entry.name);
  if(entry.isDirectory()?rustSourcesReferenceGenerated(path):entry.name.endsWith(rule.rustSourceExtension)&&rustReference.test(readFileSync(path,"utf8")))return true;
 }
 return false;
}
function crateProjectFiles(directory:string,out:string[]=[]):string[]{
 for(const entry of readdirSync(directory,{withFileTypes:true})){
  if(entry.name.startsWith(".")||entry.name==="node_modules"||entry.name==="target")continue;
  const path=join(directory,entry.name);
  if(entry.isDirectory())crateProjectFiles(path,out);
  else if(entry.name===rule.projectFile&&dirname(path).endsWith(sep+rule.crateDirectory.replaceAll("/",sep)))out.push(path);
 }
 return out;
}

test("preparation verdict follows the declared generator rule for every fixture case",()=>{
 expect(new Set(fixture.cases.map(row=>row.verdict))).toEqual(new Set(rule.verdicts));
 for(const row of fixture.cases)expect(preparationVerdictV1(row.target,()=>parseCargo(row.cargoToml),()=>row.rustConsumes),row.name).toBe(row.verdict);
 for(const row of fixture.rustReferenceCases)expect(rustReference.test(row.source),row.source).toBe(row.consumes);
});

test("every Rust crate project with a generated target declares its generator as Cargo preparation",()=>{
 const offenders:string[]=[];let checked=0;
 for(const project of crateProjectFiles(root)){
  const directory=dirname(project),projectDocument=JSON.parse(readFileSync(project,"utf8"));
  const readCargo=()=>{const path=join(directory,rule.cargoFile);return existsSync(path)?parseCargo(readFileSync(path,"utf8")):{};};
  for(const[name,target]of Object.entries<Target>(projectDocument.targets??{})){
   const verdict=preparationVerdictV1(target,readCargo,()=>rustSourcesReferenceGenerated(join(directory,"..","..")));
   if(verdict==="ignored")continue;
   checked++;
   if(verdict!=="pass")offenders.push(`${relative(root,directory)} :${name} ${verdict}`);
  }
 }
 expect(checked).toBeGreaterThanOrEqual(fixture.minimumLiveGeneratedTargets);
 expect(offenders).toEqual([]);
});
