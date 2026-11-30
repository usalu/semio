import {expect,test} from "bun:test";
import {execFileSync} from "node:child_process";
import {readFileSync} from "node:fs";
import {dirname,join,resolve} from "node:path";
import {cacheInternals,libraryBootstrap} from "../../🟨️.mjs";
const workspace=resolve(import.meta.dir,"../../../../../../../../../..");
const contracts=JSON.parse(readFileSync(join(workspace,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🔣️taxonomy.json"),"utf8")).generatorContracts;
const tracked=(glob:string)=>execFileSync("git",["ls-files","-z","--",glob],{cwd:workspace,maxBuffer:1<<28}).toString().split("\0").filter(Boolean);
const resolver=cacheInternals as unknown as {readBuildProducedCompileOutputV1(path:string,workspace:string,contracts:unknown,registry:undefined,context:object):{target:string;output:string}|undefined};
const produced=(path:string)=>resolver.readBuildProducedCompileOutputV1(path,workspace,contracts,undefined,{});

test("the stdio format claims import resolves to its owned producer instead of a missing source",async()=>{
 await libraryBootstrap;
 const claims=produced(join(workspace,"✏️s/🧑‍💻dev/🚀️entry/🧭️format-catalog/🤖️generated/stdio-format-claims.json"));
 expect(claims?.target).toBe("@semio-tech/s-dev-composition:generate-stdio-format-claims");
 const project=JSON.parse(readFileSync(join(workspace,"✏️s/🧑‍💻dev/📋️project.json"),"utf8"));
 for(const name of ["generate-stdio-format-claims","preview-stdio-format-claims","check-stdio-format-claims"])expect(Object.keys(project.targets)).toContain(name);
 expect(project.targets["generate-stdio-format-claims"].outputs).toEqual(["{workspaceRoot}/✏️s/🧑‍💻dev/🚀️entry/🧭️format-catalog/🤖️generated/stdio-format-claims.json"]);
 expect(produced(join(workspace,"✏️s/🧑‍💻dev/🚀️entry/🧭️format-catalog/📜️unrelated.json"))).toBeUndefined();
});

test("every relative import of a generated file of the dev layer names an owned producer unless the file is tracked",async()=>{
 await libraryBootstrap;
 const files=new Set(tracked("*")),unowned:string[]=[];
 for(const file of [...files].filter(path=>path.startsWith("✏️s/🧑‍💻dev/")&&/\.(ts|tsx)$/u.test(path)&&!path.includes("/🧪️tests/")&&!path.includes("/📦️packages/🦀️rust/🕸️bindings/"))){
  const source=readFileSync(join(workspace,file),"utf8");
  for(const match of source.matchAll(/(?:from\s*|import\s*\(\s*)["'](\.{1,2}\/[^"']*🤖️generated\/[^"']+)["']/gu)){
   const target=resolve(dirname(join(workspace,file)),match[1]!),local=target.slice(workspace.length+1);
   if(files.has(local))continue;
   if(produced(target)===undefined)unowned.push(file+" -> "+match[1]);
  }
 }
 expect(unowned).toEqual([]);
},60000);
