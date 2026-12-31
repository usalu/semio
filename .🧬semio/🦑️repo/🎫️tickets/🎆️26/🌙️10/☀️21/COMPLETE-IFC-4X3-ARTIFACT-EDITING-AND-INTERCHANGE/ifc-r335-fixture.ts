/** 📏 Produces a controlled millimetre counterpart of the authentic Psets column. */
import {original} from "./ifc4-depth-proof.ts";

export const metreDepth="#509=IFCEXTRUDEDAREASOLID(#504,#2,#203,3.);";
export const millimetreDepth="#509=IFCEXTRUDEDAREASOLID(#504,#2,#203,3000.);";
export const lengthUnit="#8=IFCSIUNIT(*,.LENGTHUNIT.,$,.METRE.);";

export function millimetrePsets(){
  return original()
    .replace(/IFCCARTESIANPOINT\(\(([^)]*)\)\)/gu,(_,coordinates:string)=>
      "IFCCARTESIANPOINT(("+coordinates.split(",").map(value=>(Number(value)*1000).toFixed(12)).join(",")+"))")
    .replace(lengthUnit,"#8=IFCSIUNIT(*,.LENGTHUNIT.,.MILLI.,.METRE.);")
    .replace("#504=IFCRECTANGLEPROFILEDEF(.AREA.,$,#333,0.3,0.3);","#504=IFCRECTANGLEPROFILEDEF(.AREA.,$,#333,300.,300.);")
    .replace(metreDepth,millimetreDepth);
}
