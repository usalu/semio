/** 🧭 Composes camera persistence at the existing local draft boundary. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {join,relative} from "node:path";
import {root} from "./ifc-straight-sectioned-solid-fixture.ts";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";

function replace(source:string,before:string,after:string){
  assert.equal(source.split(before).length,2,before);
  return source.replace(before,after);
}

const prototype=join(root,"🧪️prototype");
const app=join(prototype,"app.ts");
const schemaPath=join(prototype,"draft-store.schema.json");
const storePath=join(prototype,"draft-store.ts");
const historyPath=join(prototype,"draft-history.ts");
export function draftCameraUpdates(base:ReadonlyMap<string,string> = new Map()){
  const updates=new Map<string,string>();
  const plan:{file:string;before:string;after:string;bytes:number}[]=[];
  const digest=(text:string)=>createHash("sha256").update(text).digest("hex");
  function update(file:string,edit:(source:string)=>string){
    const before=readFileSync(file,"utf8"),source=base.get(file)??before,after=edit(source);
    assert.notEqual(after,source);
    updates.set(file,after);
    plan.push({file:relative(process.cwd(),file).replaceAll(String.fromCharCode(92),"/"),before:digest(before),after:digest(after),bytes:Buffer.byteLength(after)});
  }
  update(schemaPath,source=>{
    const schema=JSON.parse(source);
    assert.ok(!schema.properties.camera);
    const number=(minimum:number,maximum:number)=>({type:"number",minimum,maximum});
    const properties={yaw:number(-1000000,1000000),pitch:number(-1000000,1000000),zoom:number(0.1,20),panX:number(-4096,4096),panY:number(-4096,4096)};
    schema.properties.camera={type:"object",additionalProperties:false,required:Object.keys(properties),properties};
    return JSON.stringify(schema,null,2)+"\n";
  });
  update(storePath,source=>{
    source=replace(source,"import schema from './draft-store.schema.json';","import schema from './draft-store.schema.json';\nimport type { Camera } from './render.ts';");
    source=replace(source,"  commands: readonly unknown[];\n};","  commands: readonly unknown[];\n  camera?: Camera;\n};");
    source=replace(source,"const keys = schema.required;","const keys = schema.required;\nconst cameraShape = schema.properties.camera;");
    source=replace(source,"function requireDraft(value: unknown, capture = false): StoredIfcDraft {",`/** 📷 Captures a finite camera inside the local draft viewport limits. */
  export function captureDraftCamera(value: unknown): Camera | undefined {
    if (!value || typeof value !== 'object' || Array.isArray(value)) return;
    const camera = value as Record<keyof Camera, unknown>;
    const names = Object.keys(camera);
    if (names.length !== cameraShape.required.length) return;
    for (const key of cameraShape.required as (keyof Camera)[]) {
      const current = camera[key], { minimum, maximum } = cameraShape.properties[key];
      if (!names.includes(key) || typeof current !== 'number' || !Number.isFinite(current) || current < minimum || current > maximum) return;
    }
    const { yaw, pitch, zoom, panX, panY } = camera as Camera;
    return { yaw, pitch, zoom, panX, panY };
  }

  function requireDraft(value: unknown, capture = false): StoredIfcDraft {`);
    source=replace(source,"  if (names.length !== keys.length || keys.some(key => !Object.hasOwn(row, key)) ||","  const hasCamera = Object.hasOwn(row, 'camera');\n  if (names.length !== keys.length + Number(hasCamera) || keys.some(key => !Object.hasOwn(row, key)) ||");
    const old="  if (!source) throw new Error('Invalid IFC draft envelope');\n  return { version: 1, edition: row.edition as StoredIfcDraft['edition'], source, filename: row.filename, commands: capture ? structuredClone(row.commands) : row.commands };";
    return replace(source,old,`  const camera = hasCamera ? captureDraftCamera(row.camera) : undefined;
    if (!source || (hasCamera && !camera)) throw new Error('Invalid IFC draft envelope');
    return { version: 1, edition: row.edition as StoredIfcDraft['edition'], source, filename: row.filename, commands: capture ? structuredClone(row.commands) : row.commands,
      ...(camera ? { camera } : {}),
    };`);
  });
  update(historyPath,source=>replace(source,
    'export type Draft = Readonly<{version:1;edition:"IFC4X3_ADD2"|"IFC4"|"IFC2X3";source:Blob;filename:string;commands:readonly unknown[]}>;',
    'import type { StoredIfcDraft } from "./draft-store.ts";\n\nexport type Draft = Readonly<StoredIfcDraft>;'));
  update(app,source=>{
    source=replace(source,'import { captureIfcDraft, ifcDraftStorageEncoding, type StoredIfcDraft } from "./draft-store.ts";','import { captureDraftCamera, captureIfcDraft, ifcDraftStorageEncoding, type StoredIfcDraft } from "./draft-store.ts";');
    source=replace(source,"recoverySeed: readonly unknown[]): void {\n  earlierProperties","recoverySeed: readonly unknown[], draftCamera?: Camera): void {\n  earlierProperties");
    source=replace(source,"  resetMeasurement(true);\n  Object.assign(camera, initialCamera);","  resetMeasurement(true);\n  Object.assign(camera, draftCamera ?? initialCamera);");
    assert.equal(source.split("}, draft?.commands ?? []);").length,3);
    source=source.replaceAll("}, draft?.commands ?? []);","}, draft?.commands ?? [], draft?.camera);");
    source=replace(source,"  const savedEdit = editIdentity;\n  const binding = copy","  const savedEdit = editIdentity;\n  const savedCamera = captureDraftCamera(camera);\n  const binding = copy");
    return replace(source,"filename: current.filename, commands }, captureIfcDraft, Date.now()","filename: current.filename, commands, ...(savedCamera ? { camera: savedCamera } : {}) }, captureIfcDraft, Date.now()");
  });

  return {updates,plan};
}

if(import.meta.main)await standaloneReleaseCommand({
  app,html:join(prototype,"index.html"),build:join(prototype,"build.ts"),...draftCameraUpdates(),scope:"ifc-standalone-draft-camera-proof",planFile:"ifc-standalone-r317-plan.json",
});
