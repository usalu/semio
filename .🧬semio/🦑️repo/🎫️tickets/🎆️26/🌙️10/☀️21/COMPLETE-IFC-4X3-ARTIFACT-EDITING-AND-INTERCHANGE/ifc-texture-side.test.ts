/** 🧪 Checks one-sided texture and source corner ownership against independent geometry. */
import {expect,test} from "bun:test";
import Ajv2020 from "ajv/dist/2020.js";
import {Vector3} from "three";
import schema from "./ifc-texture-side.schema.json";
import cases from "./ifc-texture-side-cases.json";
import {textureFaceVisible,textureCornerWinding,type TextureSide} from "./ifc-texture-side.ts";

test("source-side and reflected-corner vectors are independently classified",()=>{
 expect(new Ajv2020().validate(schema,cases)).toBe(true);
 for(const {side,points,shown} of cases.faces){
  const [a,b,c]=points.map(([x,y])=>new Vector3(x,y,0));
  const nz=b!.sub(a!).cross(c!.sub(a!)).z;
  expect(side==="positive"?nz>0:nz<0).toBe(shown);
  expect(textureFaceVisible(side as TextureSide,points[0]!,points[1]!,points[2]!)).toBe(shown);
 }
 for(const {source,mesh,mask} of cases.corners){
  const direct=source.every((value,i)=>value===mesh[i]);
  const reversed=[source[0],source[2],source[1]].every((value,i)=>value===mesh[i]);
  expect(Number(direct)+2*Number(reversed)).toBe(mask);
  expect(textureCornerWinding(source,mesh,0)).toBe(mask);
 }
 expect(textureFaceVisible("positive",[0,0],[1,1],[2,2+2**-50])).toBe(false);
 expect(textureFaceVisible("negative",[NaN,0],[1,0],[0,1])).toBe(false);
 expect(textureFaceVisible(undefined,[0,0],[0,0],[0,0])).toBe(true);
});
