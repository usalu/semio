import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {readmitPlaygroundClosureV1} from "../🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

const put=(path:string,value:unknown)=>{mkdirSync(dirname(path),{recursive:true});writeFileSync(path,JSON.stringify(value));};

const scene=async(body:(context:{workspace:string;catalog:string})=>Promise<void>)=>{
 const workspace=mkdtempSync(join(tmpdir(),"readmission-")),catalog=join(workspace,"catalog");
 put(join(catalog,"🗂️sources.json"),fixture.sources);put(join(catalog,"🚀️playgrounds.json"),fixture.playgrounds);put(join(catalog,"🩺️diagnostics.json"),fixture.diagnostics);
 for(const[owner,descriptor]of Object.entries(fixture.descriptors))put(join(workspace,owner,"🔣️.json"),descriptor);
 try{await body({workspace,catalog});}finally{rmSync(workspace,{recursive:true,force:true});}
};

test("only the stale plugins of the variant's closure are described and admitted again, as the python oracle selects them (fixture, language-agnostic)",()=>scene(async({workspace,catalog})=>{
 const described:string[][]=[],remaining=fixture.diagnostics.filter(row=>!fixture.expected.includes(row.pluginId));
 const root=await readmitPlaygroundClosureV1(workspace,catalog,"cad",{describe:async ids=>{described.push([...ids]);},regenerate:async()=>{put(join(catalog,"🩺️diagnostics.json"),remaining);return catalog;}});
 const oracle=spawnSync(Bun.which("python3")??"python",["-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"🔣️.json"),"cad"],{encoding:"utf8"});
 expect(described).toEqual([fixture.expected]);
 expect(JSON.parse(oracle.stdout)).toEqual(fixture.expected);
 expect(root).toBe(catalog);
}));

test("a closure without stale plugins is left alone",()=>scene(async({workspace,catalog})=>{
 put(join(catalog,"🩺️diagnostics.json"),fixture.diagnostics.filter(row=>row.pluginId==="draw"));
 let calls=0;
 await readmitPlaygroundClosureV1(workspace,catalog,"cad",{describe:async()=>{calls++;},regenerate:async()=>{calls++;return catalog;}});
 expect(calls).toBe(0);
}));

test("a plugin that stays withheld after its description is refused by name",()=>scene(async({workspace,catalog})=>{
 await expect(readmitPlaygroundClosureV1(workspace,catalog,"cad",{describe:async()=>{},regenerate:async()=>catalog})).rejects.toThrow("cad, cad-extension");
}));

test("a hosted playground readmits its guest when only the guest descriptor is missing",()=>scene(async({workspace,catalog})=>{
 put(join(catalog,"🚀️playgrounds.json"),[{variant:"cad",pluginId:"cad",guests:["nest"]}]);
 put(join(catalog,"🩺️diagnostics.json"),fixture.diagnostics.filter(row=>row.pluginId==="nest"));
 const described:string[][]=[];
 await readmitPlaygroundClosureV1(workspace,catalog,"cad",{
  describe:async ids=>{described.push([...ids]);put(join(workspace,"hub/nest/component/🔣️.json"),{});},
  regenerate:async()=>{put(join(catalog,"🩺️diagnostics.json"),[]);return catalog;},
 });
 expect(described).toEqual([["nest"]]);
}));
