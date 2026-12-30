/** 🧰 Composes exact cube diagnostics and IFC4 type material inspection. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {join,resolve} from "node:path";
import {root} from "./ifc-straight-sectioned-solid-fixture.ts";
import {cubeBoundaryUpdates} from "./ifc-cube-polyline-boundary-overlay.ts";
import {guardedTypeLayerNonAppUpdates,plan as typePlan} from "./ifc4-type-layer-portable.ts";
import {typeLayerApp} from "./ifc4-type-layer-ui.ts";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";

const digest=(bytes:string|Buffer)=>createHash("sha256").update(bytes).digest("hex");
const prototype=join(root,"🧪️prototype");
const app=join(prototype,"app.ts");
const input=(name:string,overrides:ReadonlyMap<string,string>)=>{
  const file=join(prototype,name);
  return overrides.get(file)??readFileSync(file,"utf8");
};
const scope="ifc-standalone-cube-boundary-and-type-material";

export function r323Candidate(base:ReadonlyMap<string,string>=new Map()){
  for(const [name,pin] of [
    ["ifc4-type-layer-portable.ts","eddbc28221c64d97d31fd309889d44bcd4a5592c3688ea1577153f581c3c5208"],
    ["ifc4-type-layer-ui.ts","5b6ce891cf24f4e6cd27540d42b47681018db21adccc88cf22eefa87fdc48410"],
    ["ifc4-type-layer-owner-overlay.ts","ee44b9fbecedc6516649b4070b2dec0bb3b5e008d64ace3ac62cee8d759795a7"],
    ["ifc4-type-layer-plan.json","71bc1ab4a2ab68cd8e50df19e4e9adc69e06f7aa7c6e4a611e1638a96c9586cb"],
  ] as const)assert.equal(digest(readFileSync(new URL("./"+name,import.meta.url))),pin,name);
  const cube=cubeBoundaryUpdates();
  const actualApp=input("app.ts",base);
  const typeApp=typePlan.find(row=>resolve(row.file)===app);
  const cubeApp=cube.plan.find(row=>resolve(row.file)===app);
  assert.ok(typeApp&&cubeApp);
  assert.equal(digest(actualApp),typeApp.before);
  assert.equal(digest(typeLayerApp(actualApp)),typeApp.after);
  const typed=guardedTypeLayerNonAppUpdates(input("material-inspector.ts",base),input("material-panel.ts",base));
  assert.ok([...typed].every(([file])=>!cube.updates.has(file)));
  const cubeSource=cube.updates.get(app);
  assert.ok(cubeSource);
  assert.equal(digest(cubeSource),cubeApp.after);
  const composed=typeLayerApp(cubeSource);
  const updates=new Map([...cube.updates,...typed,[app,composed] as const]);
  const plan=[
    ...cube.plan.map(row=>resolve(row.file)===app?{...row,after:digest(composed),bytes:Buffer.byteLength(composed)}:row),
    ...typePlan.filter(row=>resolve(row.file)!==app),
  ];
  assert.equal(updates.size,plan.length);
  return {updates,plan};
}

export function r323Command(config:ReturnType<typeof r323Candidate>){
  return standaloneReleaseCommand({
    app,html:join(prototype,"index.html"),build:join(prototype,"build.ts"),
    ...config,scope,planFile:"ifc-standalone-r323-plan.json",
  });
}


