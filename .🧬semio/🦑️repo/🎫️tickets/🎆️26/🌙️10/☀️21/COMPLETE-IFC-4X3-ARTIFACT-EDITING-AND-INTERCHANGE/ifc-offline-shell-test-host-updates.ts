/** 📦 Routes three offline test hosts through the verified release manifest. */
import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {join,resolve} from "node:path";

function replace(source:string,old:string,next:string){
  assert.equal(source.split(old).length,2,old);
  return source.replace(old,next);
}
const read='import {readdir,readFile} from "node:fs/promises";';
const imported='import {readShellTestAssets} from "./ifc-offline-shell-test-assets.ts";';
const paths=resolve(import.meta.dirname);
const sources:readonly [string,(source:string)=>string][]=[
  ["ifc-offline-shell-integrity-browser.test.ts",source=>replace(
    replace(source,read,imported),
    '  const roster=new Map(await Promise.all((await readdir(directory)).map(async name=>[name,await readFile(resolve(directory,name))] as const)));',
    '  const roster=await readShellTestAssets(directory);',
  )],
  ["ifc-offline-shell-update-browser.test.ts",source=>replace(
    replace(source,read,imported),
    '  return new Map(await Promise.all((await readdir(directory)).map(async name=>[name,await readFile(resolve(directory,name))] as const)));',
    '  return readShellTestAssets(directory);',
  )],
  ["ifc-offline-shell-package.test.ts",source=>replace(
    replace(source,read,imported),
    'const names=(await readdir(directory)).filter(name=>name!==".ifc-poc.json");\nconst assets=new Map(await Promise.all(names.map(async name=>[name,await readFile(resolve(directory,name))] as const)));',
    'const assets=await readShellTestAssets(directory);',
  )],
];
export const shellHostUpdates=new Map(sources.map(([name,edit])=>{
  const file=join(paths,name),old=readFileSync(file,"utf8");
  return [file,edit(old)] as const;
}));
