/** 🛡️ Contract: no source file of the framework reaches the shared fleet store with a synchronous file system call without asking `storeGateV1`; a file that builds paths below `"v1"` and calls such a function either imports the gate or is named, with its reason, in the fixture.
 * @see ../🧫️fixtures/🛡️law.json the exemptions */
import {expect,test} from "bun:test";
import {existsSync,readdirSync,readFileSync,statSync} from "node:fs";
import {dirname,join,relative,sep} from "node:path";
import fixture from "../🧫️fixtures/🛡️law.json" with {type:"json"};

const root=(()=>{let directory=import.meta.dir;while(!directory.endsWith("🧰️framework")&&dirname(directory)!==directory)directory=dirname(directory);return directory;})();
const sources=(directory:string):string[]=>{
 const found:string[]=[];
 for(const entry of readdirSync(directory,{withFileTypes:true})){
  if(entry.name==="node_modules"||entry.name.startsWith(".")||entry.name==="🧪️tests"||entry.name==="target")continue;
  const path=join(directory,entry.name);
  if(entry.isDirectory())found.push(...sources(path));
  else if(/\.(ts|mjs)$/u.test(entry.name)&&!/\.test\.|\.d\.ts$/u.test(entry.name))found.push(path);
 }
 return found;
};
const norm=(path:string):string=>relative(root,path).split(sep).join("/");

test("every file that builds a path below the layout of the fleet store and calls a synchronous file system function imports the store gate or is exempt with a reason",()=>{
 const needle=fixture.needle,synchronous=new RegExp(fixture.synchronous,"u"),exempt=new Set(fixture.exempt.map(row=>row.path)),offenders:string[]=[];
 for(const file of sources(root)){
  const text=readFileSync(file,"utf8");
  if(!text.includes(needle)||!synchronous.test(text))continue;
  if(text.includes(fixture.gate)||exempt.has(norm(file)))continue;
  offenders.push(norm(file));
 }
 expect(offenders).toEqual([]);
});

test("every exemption names a file that exists, has a reason and does not import the gate (an exemption that became gated is removed)",()=>{
 for(const row of fixture.exempt){
  const path=join(root,row.path);
  expect(existsSync(path)&&statSync(path).isFile(),row.path).toBe(true);
  expect(row.reason.length,row.path).toBeGreaterThan(10);
  expect(readFileSync(path,"utf8").includes(fixture.gate),row.path).toBe(false);
 }
});
