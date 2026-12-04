/** 🧂️ Contract: the runtime transpiler cache never hands one root the output another root wrote. Two overlays that hold identical bytes and answer through the tool image plugin get cache entries of their own, whichever of them is deleted, while the salt line names the realpath root exactly as an independent Python reading does.
 * @see ../../🟦️.ts landImageSaltV1
 * @see ../../🧬️schema/🔣️.json transpileSalt */
import {afterAll,expect,test} from "bun:test";
import Ajv from "ajv";
import {spawnSync} from "node:child_process";
import {mkdirSync,mkdtempSync,readdirSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
import schema from "../../🧬️schema/🔣️.json" with {type:"json"};
import policy from "../../🔣️.json" with {type:"json"};
import {landImageSaltV1} from "../../🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

const here=dirname(fileURLToPath(import.meta.url)),oracle=join(here,"🐍️.py"),child=join(here,"🏃️child.ts"),fixtureFile=join(here,"🔣️.json");
const temporary:string[]=[];
const directory=():string=>{const path=realpathSync(mkdtempSync(join(tmpdir(),"semio-salt-")));temporary.push(path);return path;};
afterAll(()=>{for(const path of temporary)rmSync(path,{recursive:true,force:true});});

const python=(...args:string[]):unknown=>{
 const run=spawnSync("python3",["-I",oracle,...args],{encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 return JSON.parse(run.stdout);
};
const padding=Array.from({length:1500},(_,index)=>`export function f${index}(a:number,b:string){const r=[a,b,${index}].map(z=>String(z)).join("-");return r+"padding-padding-${index}";}`).join("\n");
const overlay=(parent:string,name:string,dependency:number):string=>{
 const root=join(parent,name),tool=join(root,"🧰️framework");
 mkdirSync(join(tool,"🧬️s"),{recursive:true});
 writeFileSync(join(tool,"main.ts"),`import {x} from "./🧬️s/dep.ts";\nimport data from "./🧬️s/data.json" with {type:"json"};\nexport const value=x+data.v;\nexport const where=import.meta.url;\n${padding}\n`);
 writeFileSync(join(tool,"🧬️s","dep.ts"),`export const x=${dependency};\n`);
 writeFileSync(join(tool,"🧬️s","data.json"),`{"v":${dependency*10}}\n`);
 return root;
};
const run=(cache:string,root:string):Record<string,unknown>=>{
 const process=spawnSync(Bun.argv[0]!,[child,root,join(root,"🧰️framework","main.ts")],{encoding:"utf8",env:{...Object.fromEntries(Object.entries(Bun.env).filter(([,value])=>typeof value==="string")),BUN_RUNTIME_TRANSPILER_CACHE_PATH:cache}});
 expect(process.status,process.stderr).toBe(0);
 return JSON.parse(process.stdout.trim().split("\n").pop()!);
};

test("the policy and the salt fixture answer their schema",()=>{
 const ajv=new Ajv({strict:false,allowUnionTypes:true});
 expect(ajv.compile({definitions:schema.definitions,$ref:"#/definitions/Policy"})(policy)).toBe(true);
 expect(ajv.compile({definitions:schema.definitions,$ref:"#/definitions/SaltFixture"})(fixture)).toBe(true);
 expect(fixture.prefix).toBe(policy.transpileSalt.prefix);
 expect(fixture.digestLength).toBe(policy.transpileSalt.digestLength);
});

test("the salt line of a root equals the expectation and the independent Python reading, and two roots never share one",()=>{
 const independent=python("lines",fixtureFile) as {name:string;line:string}[];
 for(const [index,row] of fixture.cases.entries()){
  expect(landImageSaltV1(row.root),row.name).toBe(row.line);
  expect(independent[index]!.line,row.name).toBe(row.line);
 }
 expect(landImageSaltV1(fixture.cases[0]!.root)).toBe(landImageSaltV1(fixture.cases[3]!.root));
 const lines=new Set(fixture.cases.slice(0,3).map(row=>landImageSaltV1(row.root))),prefixed=landImageSaltV1(fixture.cases[4]!.root);
 expect(lines.size).toBe(3);
 expect(lines.has(prefixed)).toBe(false);
});

test("two overlays of identical bytes get cache entries of their own: a deleted peer overlay is not imported and a present one is not loaded in place of the own",()=>{
 const parent=directory(),cache=directory(),first=overlay(parent,"first",1),second=overlay(parent,"second",2),third=overlay(parent,"third",1);
 const own=run(cache,first),other=run(cache,second);
 expect(own.error).toBeUndefined();
 expect(own.value).toBe(11);
 expect(other.value).toBe(22);
 expect(String(other.where).startsWith("file://"+second)).toBe(true);
 rmSync(first,{recursive:true,force:true});
 const heir=run(cache,third);
 expect(heir.error).toBeUndefined();
 expect(heir.value).toBe(11);
 expect(run(cache,second).value).toBe(22);
 const rows=python("piles",cache,first,second,third) as Record<string,string[]>;
 const entries=Object.values(rows);
 expect(readdirSync(cache).some(name=>name.endsWith(".pile"))).toBe(true);
 expect(entries.some(roots=>roots.includes(first))).toBe(true);
 expect(entries.some(roots=>roots.includes(second))).toBe(true);
 expect(entries.filter(roots=>roots.includes(first)&&roots.length>1)).toEqual([]);
 expect(entries.filter(roots=>roots.includes(second)&&roots.length>1)).toEqual([]);
});
