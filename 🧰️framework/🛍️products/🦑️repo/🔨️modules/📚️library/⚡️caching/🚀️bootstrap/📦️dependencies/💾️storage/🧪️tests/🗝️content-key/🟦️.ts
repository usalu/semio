import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {join,resolve} from "node:path";
import {javascriptDependencyContentKeyV1,javascriptDependencyWorkspaceLinksConfinedV1} from "../../🟦️.ts";
import {javascriptInstallSchemaV1 as installSchema} from "../../🧱️schemas/🟦️.ts";
import fixture from "./🔣️.json";

const input=(row:(typeof fixture.cases)[number])=>({linkRoot:resolve(row.linkRoot),scope:row.scope,members:row.members,mode:row.mode as "sync"|"lock",material:row.material.map(item=>({path:item.path,bytes:Buffer.from(item.text)}))});
const oracle=()=>{const run=spawnSync("python3",["-I",join(import.meta.dirname,"🐍️.py")],{input:JSON.stringify({cases:fixture.cases.map(row=>({...row,linkRoot:resolve(row.linkRoot)})),links:fixture.links,recipe:installSchema.$defs.ProducerRecipeProtocol.const,runtime:installSchema.$defs.ManagerProtocol.const.runtime,platform:process.platform,arch:process.arch,modeIdentity:installSchema.$defs.SourceOwnerInputGroupProtocol.const.modeIdentity}),encoding:"utf8"});expect(run.status,run.stderr).toBe(0);return JSON.parse(run.stdout) as {keys:string[];confined:boolean[]};};

test("the content key equals the python oracle, is stable for one link root and differs between two",()=>{
 const expected=oracle().keys;
 fixture.cases.forEach((row,index)=>{expect(javascriptDependencyContentKeyV1(input(row)),row.name).toBe(expected[index]);});
 const [live,lane,lock]=fixture.cases.map(row=>javascriptDependencyContentKeyV1(input(row)));
 expect(javascriptDependencyContentKeyV1(input(fixture.cases[0]!))).toBe(live!);
 expect(lane).not.toBe(live);expect(lock).not.toBe(live);
});

test("a root-qualified or escaping input path and a non canonical link root are refused",()=>{
 const base=input(fixture.cases[0]!);
 for(const path of["/Users/x/bun.lock","../bun.lock","","a\\b"])expect(()=>javascriptDependencyContentKeyV1({...base,material:[{path,bytes:Buffer.from("x")}]}),path).toThrow();
 for(const linkRoot of["relative","/work/../live","/work/live/",""])expect(()=>javascriptDependencyContentKeyV1({...base,linkRoot}),linkRoot).toThrow();
});

test("workspace links of a generation lie under its own link root, equal to the python oracle",()=>{
 const expected=oracle().confined;
 fixture.links.forEach((row,index)=>{expect(javascriptDependencyWorkspaceLinksConfinedV1(row.linkRoot,row.links),row.name).toBe(row.confined);expect(row.confined,row.name).toBe(expected[index]!);});
});
