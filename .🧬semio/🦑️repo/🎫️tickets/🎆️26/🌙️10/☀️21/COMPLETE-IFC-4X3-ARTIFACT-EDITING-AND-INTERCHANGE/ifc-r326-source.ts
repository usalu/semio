/** 🧰 Composes exact material values and the edition-specific sharp I profile. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {join,relative,resolve} from "node:path";
import {root} from "./ifc-straight-sectioned-solid-fixture.ts";
import {guardedMaterialCaptureNonAppUpdates,materialCaptureApp,plan as materialPlan} from "./ifc4-material-capture-portable.ts";
import {sharpIR325} from "./ifc2x3-sharp-i-overlay.ts";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";

const digest=(bytes:string|Buffer)=>createHash("sha256").update(bytes).digest("hex");
const owner=join(root,"🧪️prototype");
const app=join(owner,"app.ts");
const geometry=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/📐️geometry/🟦️.ts");
const fileName=(file:string)=>relative(process.cwd(),file).replaceAll("\\","/");

export function r326Changes(base:ReadonlyMap<string,string>=new Map()){
  for(const [file,pin] of [
    ["ifc4-material-capture-portable.ts","1b910664ad8da46d083edcf22114585a5c5237794a57b777c36cb9b43acde9cc"],
    ["ifc4-material-capture-plan.json","b4db17817e7a0cc972577469af5f0dc051f74b1580e55479b9546b7033dae442"],
    ["ifc4-material-capture-ui.ts","e5300b9c205b0f1b9681d94ba097da9cacc9caf21e4ef559a3543025dd1ec483"],
    ["ifc4-material-capture-overlay.ts","e9e82d96cbfc22f293093243617ded58c8ac9b11692b07e64f181e272f138278"],
    ["ifc2x3-sharp-i-overlay.ts","b5d724e6bf87023f114e5c6ffc58829b002b1aaea7732b59e6ea51790114c38c"],
  ] as const)assert.equal(digest(readFileSync(new URL("./"+file,import.meta.url))),pin,file);
  const oldApp=base.get(app)??readFileSync(app,"utf8");
  const oldGeometry=base.get(geometry)??readFileSync(geometry,"utf8");
  const next=guardedMaterialCaptureNonAppUpdates(base);
  assert.ok(!next.has(app)&&!next.has(geometry));
  const appSource=materialCaptureApp(oldApp);
  assert.equal(digest(appSource),"b0edc738c3f7d7631eebeea754646f24cbe62098fadad935e321d1860e1e8b7f");
  const geometrySource=sharpIR325(oldGeometry);
  const updates=new Map([...next,[app,appSource] as const,[geometry,geometrySource] as const]);
  const plan=[
    ...materialPlan.filter(row=>resolve(row.file)!==app),
    {file:fileName(app),before:digest(oldApp),after:digest(appSource),bytes:Buffer.byteLength(appSource)},
    {file:fileName(geometry),before:digest(oldGeometry),after:digest(geometrySource),bytes:Buffer.byteLength(geometrySource)},
  ];
  assert.equal(updates.size,plan.length);
  return {updates,plan};
}

export function r326Run(config:ReturnType<typeof r326Changes>){
  return standaloneReleaseCommand({
    ...config,app,html:join(owner,"index.html"),build:join(owner,"build.ts"),
    scope:"ifc-standalone-earlier-material-precision-and-sharp-i",planFile:"ifc-standalone-r326-plan.json",
  });
}
