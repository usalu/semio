import { expect,test } from "bun:test";
import { JSDOM } from "jsdom";
import { spawnedWindowTabIdentityAttributesV1 } from "../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📋️panel-hosting/🪪️window-identity/🟦️.ts";
import { nativeProgramOwnersV1,NATIVE_PROGRAM_TAB } from "./🪪️owner.ts";
import { assertOwnedProgram,ownedJourneyWindow } from "./🚪️entry/🟦️.ts";
import fixture from "../🧫️fixtures/🪪️owner.json";

test("release dock identity witnesses visible and inactive windows",()=>{
 const host=new JSDOM("<!doctype html>").window.document;
 for(const row of fixture){
  const tab=host.createElement("div");
  tab.setAttribute("data-slot","mode-dock-tab");
  tab.setAttribute("data-window-id",row.parent ?? row.window);
  tab.setAttribute("data-stack-active",String(!row.hidden && row.plugin==="stdio"));
  if(row.id){
   const attributes=spawnedWindowTabIdentityAttributesV1({app:row.app,id:row.id,plugin:row.plugin,window:row.window});
   for(const [name,value] of Object.entries(attributes))tab.setAttribute(name,value);
  }
  host.body.append(tab);
 }
 const owners=nativeProgramOwnersV1([...host.querySelectorAll(NATIVE_PROGRAM_TAB)]);
 expect(owners).toEqual([{id:"native::ifc",pluginId:"stdio",appId:"ifc"},{id:"peer::ifc",pluginId:"stdio",appId:"ifc"},{id:"other::ifc",pluginId:"other",appId:"ifc"}]);
 const expected={pluginId:"stdio",appId:"ifc"};
 assertOwnedProgram(["native::ifc::mesh","native::ifc::details"],owners,expected);
 expect(ownedJourneyWindow(["native::ifc::mesh","native::ifc::details"],owners,expected,"mesh")).toBe("native::ifc::mesh");
 expect(()=>assertOwnedProgram(["other::ifc::mesh"],owners,expected)).toThrow("does not belong");
 expect(()=>assertOwnedProgram(["ghost::ifc::mesh"],owners,expected)).toThrow("does not belong");
 expect(()=>assertOwnedProgram(["native::ifc::mesh","peer::ifc::mesh"],owners,expected)).toThrow("multiple mounted programs");
 const surfaces=[...host.querySelectorAll(NATIVE_PROGRAM_TAB)];
 surfaces[1]!.setAttribute("data-window-owner-plugin-id","other");
 expect(()=>nativeProgramOwnersV1(surfaces)).toThrow("Conflicting mounted program");
});
