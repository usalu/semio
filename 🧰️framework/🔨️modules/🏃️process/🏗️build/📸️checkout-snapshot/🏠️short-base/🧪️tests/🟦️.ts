import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {posix,win32} from "node:path";
import {join} from "node:path";
import {fileURLToPath} from "node:url";
import {snapshotBaseV1} from "../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🪨️lane-store/🟦️.ts";
import {landOverlayBaseV1} from "../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🏠️overlay-base/🟦️.ts";
import {checkoutSnapshotBaseV1} from "../../🟦️.ts";
import {checkoutShortParentV1,checkoutSnapshotMaterializationPrefixV1,checkoutSnapshotShortBaseV1} from "../🟦️.ts";
import fixture from "./🧫️fixtures/🔣️.json";

const flavorOf=(name:string)=>name==="win32"?win32:posix;
const observedDevices=(row:(typeof fixture.cases)[number])=>(path:string):number|undefined=>{
 const devices=row.devices as Record<string,number>,flavor=flavorOf(row.flavor);
 for(let current=path;;current=flavor.dirname(current)){
  if(devices[current]!==undefined)return devices[current];
  if(flavor.dirname(current)===current)return;
 }
};
const compute=(row:(typeof fixture.cases)[number])=>{const flavor=flavorOf(row.flavor),deviceOf=observedDevices(row),parent=checkoutShortParentV1(row.root,row.environment,row.home,deviceOf,flavor);return {parent,base:checkoutSnapshotShortBaseV1(row.root,row.environment,row.home,deviceOf,flavor)};};

test("every fixture case places the checkout snapshots beside the lanes on the right volume and equals an independent pathlib computation (oracle: Python)",()=>{
 const python=spawnSync("python3",["-I",fileURLToPath(new URL("./🐍️.py",import.meta.url)),fileURLToPath(new URL("./🧫️fixtures/🔣️.json",import.meta.url))],{encoding:"utf8"});
 expect(python.status,python.stderr).toBe(0);
 expect(fixture.cases.map(compute)).toEqual(JSON.parse(python.stdout));
});

test("the parent is the parent of the scratch overlays of repo land, so both sit on one volume (oracle: the land function)",()=>{
 for(const row of fixture.cases.filter(one=>one.flavor==="posix"&&process.platform!=="win32")){
  const deviceOf=observedDevices(row);
  expect(checkoutShortParentV1(row.root,row.environment,row.home,deviceOf,posix),row.id).toBe(landOverlayBaseV1(row.root,row.environment,row.home,deviceOf));
 }
});

test("the materialization prefix is the base, the longest identifier and one separator of the platform",()=>{
 const row=fixture.cases[0]!,devices=row.devices as Record<string,number>,deviceOf=(path:string)=>devices[path];
 expect(checkoutSnapshotMaterializationPrefixV1(row.root,row.environment,row.home,deviceOf,posix)).toBe("/Users/ueli/.l/"+checkoutShortParentV1(row.root,row.environment,row.home,deviceOf,posix).slice("/Users/ueli/.l/".length)+"/c/000000000000/");
 const windows=fixture.cases.find(one=>one.id==="windows-home")!;
 expect(checkoutSnapshotMaterializationPrefixV1(windows.root,windows.environment,windows.home,path=>(windows.devices as Record<string,number>)[path],win32).endsWith("\\c\\000000000000\\")).toBe(true);
});

test("the build root below the longest account name of 16 characters stays at 47 characters",()=>{
 expect(checkoutSnapshotMaterializationPrefixV1("/Users/"+"a".repeat(16)+"/Documents/semio",{},"/Users/"+"a".repeat(16),()=>undefined,posix).length).toBe(47);
});

test("the cut store, the lanes and the overlays of the real checkout derive from the one base of this machine",async()=>{
 const root=fileURLToPath(new URL("../../../../../../..",import.meta.url)),base=landOverlayBaseV1(root);
 expect(checkoutSnapshotBaseV1(root)).toBe(join(base,"c"));
 expect(await snapshotBaseV1(root)).toBe(join(base,"s"));
});

