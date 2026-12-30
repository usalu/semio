import {test,expect} from "bun:test";
import {verifyPackedPenPressureV1} from "./raster-pen-pressure-runner.ts";
import {verifyRasterPenPressureV1} from "./raster-pen-pressure-gate.ts";
import cases from "../../../../../../../../🧰️framework/🔨️modules/🔲️pixels/🖊️pressure/🧪️tests/🧫️fixtures/🔣️.json";
import {pressureSamplesV1} from "./raster-pen-pressure-oracle.ts";

test("packed pressure probes match existing neutral fixture and Sharp SVG",async()=>{
 for(const name of ["uniform half size","full pressure"]){
  const row=cases.cases.find(value=>value.name===name)!;
  const actual=await pressureSamplesV1(name);
  for(const [x,y,alpha] of row.probes.filter(([x,y])=>x===14&&(y===8||y===12)))expect(actual.get(x+","+y),name+" "+x+","+y).toBe(alpha);
 }
});

test("packed pressure runner is explicitly callable without launching",()=>{expect(typeof verifyPackedPenPressureV1).toBe("function");expect(typeof verifyRasterPenPressureV1).toBe("function");});
