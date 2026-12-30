import {test, expect} from "bun:test";
import {readFileSync} from "node:fs";
import {Database} from "bun:sqlite";
import {createWgpuLinkedReadsV1,wgpuLinkedProgramsV1,offerWgpuLinkedRead} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🐚️plugin-bridge/🔗️linked-read/🟦️.ts";
const row=JSON.parse(readFileSync(new URL("./linked-roster-cases.json",import.meta.url),"utf8"));
test("linked program roster follows admitted instance custody",()=>{
 const port={capture:()=>({complete:async()=>null}),publish:()=>{},report:()=>{}};const owner=createWgpuLinkedReadsV1(row.owner,port);const foreign=createWgpuLinkedReadsV1(row.foreign,port);const db=new Database(":memory:");try{
  db.run("CREATE TABLE roster(instanceId INTEGER,pluginId TEXT,appId TEXT)");expect(wgpuLinkedProgramsV1()).toEqual([]);
  expect(()=>owner.admit(row.instance,row.foreign,row.app)).toThrow();expect(()=>owner.admit(row.instance,row.owner,"")).toThrow();expect(()=>owner.admit(-1,row.owner,row.app)).toThrow();expect(wgpuLinkedProgramsV1()).toEqual([]);
  owner.admit(row.instance,row.owner,row.app);db.run("INSERT INTO roster VALUES (?,?,?)",[row.instance,row.owner,row.app]);expect(wgpuLinkedProgramsV1()).toEqual(db.query("SELECT instanceId,pluginId,appId FROM roster").all());
  expect(()=>foreign.admit(row.instance,row.foreign,row.app)).toThrow();expect(offerWgpuLinkedRead(row.instance,{tag:"unrelated"})).toBe(false);
  foreign.retire(row.instance);expect(wgpuLinkedProgramsV1()).toHaveLength(1);owner.retire(row.instance);db.run("DELETE FROM roster");expect(wgpuLinkedProgramsV1()).toEqual(db.query("SELECT instanceId,pluginId,appId FROM roster").all());
  owner.admit(row.instance,row.owner,row.app);owner.dispose();expect(wgpuLinkedProgramsV1()).toEqual([]);expect(()=>owner.admit(row.instance,row.owner,row.app)).toThrow();
 }finally{owner.dispose();foreign.dispose();db.close();}
});
