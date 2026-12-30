/** 📐 Binds the material profile inspector to the verified R321 inputs. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {guardedIProfileInspectorUpdates,plan} from "./ifc-i-profile-inspector-portable.ts";

const digest=(bytes:string|Buffer)=>createHash("sha256").update(bytes).digest("hex");
for(const [file,pin] of [
  ["ifc-i-profile-inspector-portable.ts","71f520d830a81af9aa44ec9434ce5f79bcd8011ef12c27ac96153b74948b6d35"],
  ["ifc-i-profile-inspector-overlay.ts","e5e6f638fa6d8c206a310931708249bbc1369cc02f49c16c7a8b86b40ec46667"],
  ["ifc-i-profile-inspector-plan.json","97de4671ca4fd805b38b285df7f9600cd51b9e1812ea0ecac45bec54e26f9533"],
] as const)assert.equal(digest(readFileSync(new URL("./"+file,import.meta.url))),pin);

export function r322ProfileUpdates(panelSource:string){
  return {updates:guardedIProfileInspectorUpdates(panelSource),plan};
}
