import {test,expect} from "bun:test";
import Ajv from "ajv";
import {Vector3} from "three";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import cases from "./ifc-grid-last-body-cases.json";
import schema from "./ifc-grid-last-body-cases.schema.json";
import grid from "./ifc-grid-axes-cases.json";
import {source} from "./ifc-grid-last-body-overlay.ts";
const path=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/app.ts");
const input=readFileSync(path,"utf8"),app=process.env.IFC_GRID_LAST_BODY_OVERLAY==="1"?source(input):input;
const start=app.indexOf("function activeAxis("),end=app.indexOf("function updateFrameFailure(",start);
if(start<0||end<0)throw Error("axis seam missing");
const js=new Bun.Transpiler({loader:"ts"}).transformSync(app.slice(start,end));
const run=new Function("owner","cache","editIdentity",`let axisOn=true,axisCache=cache;const placedPreview=owner=>owner.view,activeSection=()=>undefined;${js};const axis=activeAxis(owner);return {active:!!axis,visible:hasVisibleAxis(owner,axis),available:referenceAxesAvailable(owner)}`);
test("grid visibility owner cases and independent world length",()=>{
 expect(new Ajv({strict:true}).validate(schema,cases)).toBe(true);
 for(const c of cases){
  const source={},owner={source,view:{meshes:Array(c.meshes).fill({})},placed:{meshes:Array(c.placed).fill({})},hasGrid:c.hasGrid,visibility:{hidden:new Set(c.hidden?["283"]:[])},isolation:c.isolation?{id:c.isolation}:undefined,entities:new Map([["283",{typeName:"IFCGRID"}]])};
  const cache={owner,source,edit:c.stale?2:1,revision:0,framing:c.placed?undefined:{},gridBounds:new Map([["283",{}]]),lines:[{productId:283n}]};
  expect(run(owner,cache,1)).toEqual({active:c.active,visible:c.visible,available:c.available});
 }
 const [a,b]=grid.segments[0]!.points;expect(new Vector3(...a as [number,number,number]).distanceTo(new Vector3(...b as [number,number,number]))).toBe(23);
});
