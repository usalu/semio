import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {dirname,join} from "node:path";
import {readmitPlaygroundClosureV1 as readmit, type ReadmissionPortsV1} from "../🟦️.ts";
const readmitPlaygroundClosureV1=(workspace:string,catalog:string,variant:string,ports:ReadmissionPortsV1)=>readmit(workspace,catalog,variant,"full",{inspect:async()=>JSON.parse(readFileSync(join(catalog,"📇️catalog.json"),"utf8")).diagnostics,...ports});
import fixture from "./🔣️.json" with {type:"json"};

const put=(path:string,value:unknown)=>{mkdirSync(dirname(path),{recursive:true});writeFileSync(path,JSON.stringify(value));};

const update=(catalog:string,field:string,value:unknown)=>{const path=join(catalog,"📇️catalog.json"),snapshot=JSON.parse(readFileSync(path,"utf8"));put(path,{...snapshot,[field]:value});};

const scene=async(body:(context:{workspace:string;catalog:string})=>Promise<void>)=>{
 const output=process.env.SEMIO_TEST_ARTIFACT_DIR;if(!output)throw Error("Test artifact directory required");
 mkdirSync(output,{recursive:true});const workspace=mkdtempSync(join(output,"readmission-")),catalog=join(workspace,"catalog");
 put(join(catalog,"📇️catalog.json"),{version:1,entries:[],playgrounds:[],sources:fixture.sources,catalogPlaygrounds:fixture.playgrounds,diagnostics:fixture.diagnostics});
 for(const[owner,descriptor]of Object.entries(fixture.descriptors))put(join(workspace,owner,"🔣️.json"),descriptor);
 try{await body({workspace,catalog});}finally{rmSync(workspace,{recursive:true,force:true});}
};

test("only the stale plugins of the variant's closure are described and admitted again, as the python oracle selects them (fixture, language-agnostic)",()=>scene(async({workspace,catalog})=>{
 const described:string[][]=[],remaining=fixture.diagnostics.filter(row=>!fixture.expected.includes(row.pluginId));
 const root=await readmitPlaygroundClosureV1(workspace,catalog,"cad",{describe:async ids=>{described.push([...ids]);},regenerate:async()=>{update(catalog,"diagnostics",remaining);return catalog;}});
 const oracle=spawnSync(Bun.which("python3")??"python",["-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"🔣️.json"),"cad"],{encoding:"utf8"});
 expect(described).toEqual([fixture.expected]);
 expect(JSON.parse(oracle.stdout)).toEqual(fixture.expected);
 expect(root).toBe(catalog);
}));

test("a closure without stale plugins is left alone",()=>scene(async({workspace,catalog})=>{
 update(catalog,"diagnostics",fixture.diagnostics.filter(row=>row.pluginId==="draw"));
 let calls=0;
 await readmitPlaygroundClosureV1(workspace,catalog,"cad",{describe:async()=>{calls++;},regenerate:async()=>{calls++;return catalog;}});
 expect(calls).toBe(0);
}));

test("a plugin that stays withheld after its description is refused by name",()=>scene(async({workspace,catalog})=>{
 await expect(readmitPlaygroundClosureV1(workspace,catalog,"cad",{describe:async()=>{},regenerate:async()=>catalog})).rejects.toThrow("cad, cad-extension");
}));

test("a hosted playground readmits its guest when only the guest descriptor is missing",()=>scene(async({workspace,catalog})=>{
 update(catalog,"catalogPlaygrounds",[{variant:"cad",pluginId:"cad",guests:["nest"]}]);
 update(catalog,"diagnostics",fixture.diagnostics.filter(row=>row.pluginId==="nest"));
 const described:string[][]=[];
 await readmitPlaygroundClosureV1(workspace,catalog,"cad",{
  describe:async ids=>{described.push([...ids]);put(join(workspace,"hub/nest/component/🔣️.json"),{});},
  regenerate:async()=>{update(catalog,"diagnostics",[]);return catalog;},
 });
 expect(described).toEqual([["nest"]]);
}));


test("a missing selected playground is refused before describing",()=>scene(async({workspace,catalog})=>{
 update(catalog,"catalogPlaygrounds",[]);
 await expect(readmitPlaygroundClosureV1(workspace,catalog,"cad",{describe:async()=>{},regenerate:async()=>catalog,inspect:async()=>[{code:"stale-channel",pluginId:"cad"}]})).rejects.toThrow();
}));

test("a finding outside the selected closure does not force readmission",()=>scene(async({workspace,catalog})=>{
 update(catalog,"diagnostics",fixture.diagnostics.filter(row=>row.pluginId==="draw"));
 let calls=0;
 await readmitPlaygroundClosureV1(workspace,catalog,"cad",{describe:async()=>{calls++;},regenerate:async()=>catalog,inspect:async()=>[{code:"stale-channel",pluginId:"draw"}]});
 expect(calls).toBe(0);
}));

test("authoritative selected findings must be clear after regeneration",()=>scene(async({workspace,catalog})=>{
 let inspections=0;
 await expect(readmitPlaygroundClosureV1(workspace,catalog,"cad",{describe:async()=>{},regenerate:async()=>{update(catalog,"diagnostics",[]);return catalog;},inspect:async()=>{inspections++;return [{code:"stale-channel",pluginId:"cad"}];}})).rejects.toThrow();
 expect(inspections).toBe(2);
}));


test("a selected playground without its authored boot plugin is refused",()=>scene(async({workspace,catalog})=>{
 update(catalog,"sources",fixture.sources.filter(row=>row.pluginId!=="cad"));
 await expect(readmitPlaygroundClosureV1(workspace,catalog,"cad",{describe:async()=>{},regenerate:async()=>catalog})).rejects.toThrow("cad");
}));


test("the authoritative stale selection is described then checked again",()=>scene(async({workspace,catalog})=>{
 let inspections=0;const described:string[][]=[];
 const result=await readmitPlaygroundClosureV1(workspace,catalog,"cad",{
  describe:async ids=>{described.push([...ids]);},
  regenerate:async()=>{update(catalog,"diagnostics",[]);return catalog;},
  inspect:async()=>++inspections===1?[{code:"stale-channel",pluginId:"cad"}]:[],
 });
 expect(result).toBe(catalog);expect(described).toEqual([fixture.expected]);expect(inspections).toBe(2);
}));

test("readmission keeps source, playground and diagnostics in one committed generation",()=>scene(async({workspace,catalog})=>{
 const projection={version:1,entries:[],playgrounds:[],sources:fixture.sources,catalogPlaygrounds:fixture.playgrounds,diagnostics:fixture.diagnostics};
 put(join(catalog,"📇️catalog.json"),projection);
 put(join(catalog,"🩺️diagnostics.json"),fixture.diagnostics.filter(row=>row.pluginId==="draw"));
 const described:string[][]=[];
 await readmitPlaygroundClosureV1(workspace,catalog,"cad",{
  describe:async ids=>{described.push([...ids]);},
  regenerate:async()=>{put(join(catalog,"📇️catalog.json"),{...projection,diagnostics:[]});return catalog;},
 });
 expect(described).toEqual([fixture.expected]);
}));
