/** 🧪 Checks offline-shell routing and its bounded cache scope against neutral vectors. */
import {expect,test} from "bun:test";
import Ajv from "ajv";
import {shellRoute,type OfflineAsset} from "./ifc-offline-shell-policy.ts";
import vectors from "./ifc-offline-shell-cases.json";
import schema from "./ifc-offline-shell.schema.json";

const base=new URL(vectors.base);
const assets=new Map<string,OfflineAsset>([
  ["app.js",{path:"app.js",version:"app1",bytes:1,sha256:""}],
  ["edition-worker.js",{path:"edition-worker.js",version:"worker1",bytes:1,sha256:""}],
  ["wall.ifc",{path:"wall.ifc",version:"sample1",bytes:1,sha256:""}],
  ["ifc-chunk-witness.js",{path:"ifc-chunk-witness.js",bytes:1,sha256:""}],
]);
test("offline assets match only the pinned package URLs within the application scope",()=>{
  expect(new Ajv({strict:true}).validate(schema,vectors)).toBe(true);
  for(const entry of vectors.cases){
    const [label,method,mode,url,expected]=entry as [string,string,string,string,[string,string]|null];
    const route=shellRoute(base,{method,mode,url:new URL(url,base).href},assets);
    expect(route?[route.kind,route.path]:null,label).toEqual(expected);
  }
});
