import { expect, test } from "vitest";
import Ajv from "ajv";
import fixture from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🧪️tests/🚦️input-order/window-utility.json";
import { createVersionedRegisterV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🎯️input-ledger/🟦️.ts";
import { windowInputReadersV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📋️panel-hosting/🖱️input-registers/🟦️.ts";
import { resolveWindowUtilityV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🚦️input-order/🖱️viewport/window-utility.ts";

test("neutral fixture follows pane, shared tool and generation ownership",()=>{
 expect(new Ajv().validate({type:"object",required:["initial","scene","surface","events"],properties:{initial:{type:"array",minItems:2,maxItems:2,items:{type:"string"}},scene:{type:"string"},surface:{type:"string"},events:{type:"array",minItems:3,items:{type:"object",required:["target","value","generation","expected"],properties:{target:{enum:["app","left","right"]},value:{type:["string","null"]},generation:{type:"integer"},expected:{type:"array",minItems:2,maxItems:2,items:{type:"string"}}}}}}},fixture)).toBe(true);
 const app=createVersionedRegisterV1<string|null>(null),left=createVersionedRegisterV1<string|null>(fixture.initial[0]!),right=createVersionedRegisterV1<string|null>(fixture.initial[1]!);
 const read=(cell:typeof left,surface=fixture.surface)=>{const r=windowInputReadersV1(cell,app);return resolveWindowUtilityV1({surfaceId:surface,utilityId:undefined,read:r.readWindowUtility,readTool:r.readTool},fixture.surface,fixture.scene,"select")};
 expect([read(left),read(right),read(left,"foreign")]).toEqual([...fixture.initial,fixture.scene]);
 for(const row of fixture.events){const cell=row.target==="app"?app:row.target==="left"?left:right;cell.write(row.value,row.generation);expect([read(left),read(right),read(left,"foreign")]).toEqual([...row.expected,fixture.scene]);}
});
