import {expect,test} from "bun:test";
import toml from "@iarna/toml";
import {snapshotSourcePlanV1} from "../../🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

test("snapshot pins the exact generated Cargo component target and publishes its normal receipt",()=>{
 const owner={name:"gis-component",root:"p",manifest:"p/Cargo.toml"};
 for(const row of fixture){
  const source=`[package]\nname=${JSON.stringify(row.package)}\n[package.metadata.component]\npackage="semio:gis"\n[package.metadata.semio]\ncomponent-kind=${JSON.stringify(row.kind)}\n[lib]\ncrate-type=${JSON.stringify(row.crateTypes)}`;
  const parsed=toml.parse(source) as {package:{name:string;metadata:{component:{package:string};semio:{"component-kind":string}}};lib:{"crate-type":string[]}};
  const admit=parsed.package.name===owner.name&&parsed.package.metadata.component.package==="semio:gis"&&["plugin","extension"].includes(parsed.package.metadata.semio["component-kind"])&&JSON.stringify(parsed.lib["crate-type"])==='["cdylib"]'&&["component","component-model"].includes(row.target);
  expect(admit,row.name).toBe(row.eligible);
  const read=(name:string)=>name.endsWith("📋️build-owners.json")?JSON.stringify({owners:[owner]}):name.endsWith("Cargo.toml")?source:undefined;
  const plan=()=>snapshotSourcePlanV1({root:"/checkout",operation:["run",owner.name+":"+row.target+":prototype"],choice:"snapshot",environment:{SEMIO_LANGUAGE:"en"}},read);
  if(admit)expect(plan()?.outputs,row.name).toEqual([`p/.🧾️store/${row.target}.json`]);
  else expect(plan,row.name).toThrow("not declared by an owner");
 }
});
