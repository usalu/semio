/** 🌍️ The world projection of grid3d checked by three.js: authored sRGB colours in linear light, and the document's stacking axis `y` as the world's up axis `z`. */
import {expect,test} from "bun:test";
import {Color,Matrix4,SRGBColorSpace,Vector3} from "three";
import world from "./🧫️fixtures/🌐️world.json";

test("authored colours reach the shader as linear light",()=>{
 for(const row of world.colours){
  const [r,g,b,a]=row.authored.map(value=>value/255),linear=new Color().setRGB(r!,g!,b!,SRGBColorSpace);
  [linear.r,linear.g,linear.b,a!].forEach((value,at)=>expect(value).toBeCloseTo(row.linear[at]!,4));
 }
});

test("the stacking axis stands upright",()=>{
 const swap=new Matrix4().set(1,0,0,0, 0,0,1,0, 0,1,0,0, 0,0,0,1);
 for(const row of world.cells){
  const origin=row.cell.map((at,axis)=>world.cellSizes[axis]!.slice(0,at).reduce((sum,size)=>sum+size,0));
  const extent=row.cell.map((at,axis)=>world.cellSizes[axis]![at]!);
  expect(new Vector3(...origin).applyMatrix4(swap).toArray()).toEqual(row.position);
  expect(new Vector3(...extent).applyMatrix4(swap).toArray()).toEqual(row.scale);
 }
});
