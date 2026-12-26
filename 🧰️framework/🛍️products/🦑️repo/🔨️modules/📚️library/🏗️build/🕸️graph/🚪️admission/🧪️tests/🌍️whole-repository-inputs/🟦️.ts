/** ⚖️ Law: a target whose inputs are every source of the repository says that it only watches them (`metadata.semio.sourceInputObservation: "freshness"`); without it each matched module counts as compiled by the target and the graph read parses the whole repository. The offenders that exist are listed in `./🔣️.json` and may only get fewer.
 * @see ../../🟦️.ts `buildInputSourceRoleV1` */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {readFileSync} from "node:fs";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
import law from "./🔣️.json";

const here=dirname(fileURLToPath(import.meta.url)),root=(()=>{let at=here;for(;;){try{readFileSync(join(at,"📋️build-owners.json"));return at;}catch{const up=dirname(at);if(up===at)throw Error("repository root not found");at=up;}}})();
const read=(path:string)=>JSON.parse(readFileSync(join(root,path),"utf8"));
const whole=new RegExp(law.whole,"u");

function expand(values:readonly unknown[],named:Record<string,unknown[]>,active:ReadonlySet<string>):string[]{
 return values.flatMap(value=>{
  if(typeof value==="object"&&value!==null){const row=value as {fileset?:unknown;input?:unknown;projects?:unknown;dependencies?:unknown};return typeof row.fileset==="string"?[row.fileset]:typeof row.input==="string"&&row.projects===undefined&&!row.dependencies?expand([row.input],named,active):[];}
  const text=value as string;
  return text.startsWith("^")?[]:named[text]!==undefined&&!active.has(text)?expand(named[text]!,named,new Set([...active,text])):[text];
 });
}

test("a whole-repository pattern is recognised",()=>{
 for(const row of law.cases)expect(whole.test(row.pattern),row.pattern).toBe(row.whole);
});

test("no new target takes every source of the repository as compiled input, equal to an independent reading",()=>{
 const shared=read("nx.json").namedInputs??{},found:string[]=[];
 for(const owner of read("📋️build-owners.json").owners as {manifest:string}[]){
  if(!owner.manifest.endsWith("project.json"))continue;
  const project=read(owner.manifest),named={...shared,...project.namedInputs};
  for(const [name,target] of Object.entries((project.targets??{}) as Record<string,{inputs?:unknown[];metadata?:{semio?:{sourceInputObservation?:string}}}>)){
   if(target.metadata?.semio?.sourceInputObservation==="freshness")continue;
   if(expand(target.inputs??["default"],named,new Set()).some(pattern=>whole.test(pattern)))found.push(project.name+":"+name);
  }
 }
 found.sort();
 const model=spawnSync("python3",["-I",join(here,"🐍️.py"),root]);
 expect(model.stderr.toString()).toBe("");
 expect(JSON.parse(model.stdout.toString())).toEqual(found);
 expect(found.filter(name=>!law.known.includes(name as never)),"declare these targets freshness, or narrow their inputs").toEqual([]);
 expect(law.known.filter(name=>!found.includes(name)),"these are fixed: remove them from the list").toEqual([]);
});
