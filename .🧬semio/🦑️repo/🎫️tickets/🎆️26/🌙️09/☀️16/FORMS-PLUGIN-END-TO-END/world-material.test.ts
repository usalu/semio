import {test,expect} from "bun:test";
import {MeshBasicMaterial,MeshPhysicalMaterial,MeshStandardMaterial} from "three";
import {worldSurfaceMaterial} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🎨️mesh-render/🧶️surface-material/🟦️.ts";
import cases from "./world-material.json";

test("surface materials retain glTF color and physical semantics",()=>{
  for(const row of cases){
    const material=worldSurfaceMaterial(row.name,row.source,false);
    const oracle=row.kind==="MeshPhysicalMaterial"?new MeshPhysicalMaterial():row.kind==="MeshBasicMaterial"?new MeshBasicMaterial():new MeshStandardMaterial();
    expect(material.type).toBe(oracle.type);
    expect(material.opacity).toBeCloseTo(row.opacity);
    row.source.baseColor.slice(0,3).forEach((value,index)=>expect(material.color.toArray()[index]).toBeCloseTo(value));
    if("clearcoat" in row.source) expect((material as MeshPhysicalMaterial).clearcoat).toBeCloseTo(row.source.clearcoat!);
    material.dispose();oracle.dispose();
  }
});
