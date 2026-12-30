import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {dirname,resolve} from "node:path";
import {plugin} from "bun";

export const typePreview=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/type-preview.ts");
export const preimage="352cc438dc292f2c9a770c7c3487ace71c69a15fc2db07dc8144a0d2c76f67e1";
export function polygonalTypeSource(source:string):string {
  const anchors=[
    [
      'import {IfcTriangulatedFaceWork} from "./geometry/triangulated.ts";',
      'import {IfcTriangulatedFaceWork} from "./geometry/triangulated.ts";\nimport {ifcPolygonalFaceSetSteps} from "./geometry/polygonal.ts";',
    ],
    [
      '/** 🧭️ Resolve released type-map declarations and evaluate triangulations in represented local coordinates. */',
      '/** 🧭️ Resolve type-map face sets in represented local coordinates. */',
    ],
    [
      "    if(item.name!==\"IFCTRIANGULATEDFACESET\"){diagnostics.push({code:\"geometry.type-unsupported-item\",severity:\"warning\",message:\"Type preview currently supports triangulated face sets only\",entityIds:[typeId,map.id,item.id]});continue;}\n    const work=await runIfcIoSteps(IfcTriangulatedFaceWork.captureSteps(graph,item,world,scale,remaining),control,\"type-triangulation\");let mesh:Pick<IfcTriangleMesh,\"positions\"|\"indices\"|\"normals\"|\"normalIndices\">;\n    await runIfcIoSteps(work.verticesSteps(),control,\"vertices\");await runIfcIoSteps(work.normalsSteps(),control,\"normals\");await runIfcIoSteps(work.pnSteps(),control,\"pn\");await runIfcIoSteps(work.trianglesSteps(),control,\"triangles\");await runIfcIoSteps(work.previewValidationSteps(),control,\"validation\");mesh=work.mesh();",
      "    let mesh:Pick<IfcTriangleMesh,\"positions\"|\"indices\"|\"normals\"|\"normalIndices\">;\n    if(item.name===\"IFCPOLYGONALFACESET\") {\n     mesh=await runIfcIoSteps(ifcPolygonalFaceSetSteps(graph,item,world,scale,remaining),control,\"type-polygonal\");\n    }else if(item.name===\"IFCTRIANGULATEDFACESET\") {\n     const work=await runIfcIoSteps(IfcTriangulatedFaceWork.captureSteps(graph,item,world,scale,remaining),control,\"type-triangulation\");\n     await runIfcIoSteps(work.verticesSteps(),control,\"vertices\");\n     await runIfcIoSteps(work.normalsSteps(),control,\"normals\");\n     await runIfcIoSteps(work.pnSteps(),control,\"pn\");\n     await runIfcIoSteps(work.trianglesSteps(),control,\"triangles\");\n     await runIfcIoSteps(work.previewValidationSteps(),control,\"validation\");\n     mesh=work.mesh();\n    }else {\n     diagnostics.push({code:\"geometry.type-unsupported-item\",severity:\"warning\",message:\"Type preview supports triangulated and polygonal face sets\",entityIds:[typeId,map.id,item.id]});\n     continue;\n    }",
    ],
  ] as const;
  for(const [a,b] of anchors){
    if(source.split(a).length!==2)throw Error("polygonal type anchor: "+a.slice(0,100));
    source=source.replace(a,b);
  }
  return source;
}
export function register():void {
  const original=readFileSync(typePreview,"utf8");
  if(createHash("sha256").update(original).digest("hex")!==preimage)throw Error("Polygonal type preview preimage changed");
  const source=polygonalTypeSource(original);
  plugin({name:"polygonal-type-preview",setup(build){build.onLoad({filter:/type-preview[.]ts$/},({path})=>path===typePreview?{contents:source,loader:"ts",resolveDir:dirname(typePreview)}:undefined);}});
}
