/** 🛡️ DRAFT (not in the live tree): every file under a collector scan root that deletes calls the in-use registry before it deletes, or is exempt with a stated reason in the schema (`collectors.exempt`: the collector's own temporaries only). No transition list: a deleting file that neither guards nor is exempt fails, and an exemption of a file that does not delete or that already guards fails too. Goes to `🔒️in-use/🧪️tests/🛡️law/🟦️.ts` after FLIGHT 88 VIEW READY, in one cut with the wiring.
 * @see ../../🧬️schema/🔣️.json */
import {expect,test} from "bun:test";
import {readdirSync,readFileSync,statSync} from "node:fs";
import {join,relative} from "node:path";
import schema from "../../🧬️schema/🔣️.json" with {type:"json"};

const library=join(import.meta.dir,"../../../../../../"),law=schema.collectors as {scan:readonly string[];guard:string;exempt:Readonly<Record<string,{en:string;de:string}>>},deleting=/\b(?:rmSync|unlinkSync|rmdirSync|rmdir|unlink)\(|\bfs\.rm\(|\brm\(|remove_file|remove_dir_all/u;
const walk=(directory:string):string[]=>readdirSync(directory).flatMap(name=>{
 if(name==="🧪️tests"||name==="node_modules")return[];
 const path=join(directory,name);
 return statSync(path).isDirectory()?walk(path):/\.(?:ts|mjs|rs)$/u.test(name)&&!name.endsWith(".test.ts")?[path]:[];
});
const deleters=()=>law.scan.flatMap(root=>walk(join(library,root))).map(path=>relative(library,path).replaceAll("\\","/")).filter(path=>deleting.test(readFileSync(join(library,path),"utf8")));
const guards=(path:string)=>readFileSync(join(library,path),"utf8").includes(law.guard);

test("every deleting collector file asks the in-use registry or is exempt with a reason",()=>{
 expect(deleters().filter(path=>!guards(path)&&law.exempt[path]===undefined),"call requireNotInUseV1 before the deletion, or declare the file as the collector's own temporaries with a reason in the schema").toEqual([]);
});

test("every exemption names a deleting file that does not guard and states its reason in both languages",()=>{
 const all=deleters();
 for(const [path,reason] of Object.entries(law.exempt)){
  expect(all.includes(path),path+" does not delete: drop the exemption").toBe(true);
  expect(guards(path),path+" already guards: drop the exemption").toBe(false);
  expect(reason.en.length>20&&reason.de.length>20,path).toBe(true);
 }
});
