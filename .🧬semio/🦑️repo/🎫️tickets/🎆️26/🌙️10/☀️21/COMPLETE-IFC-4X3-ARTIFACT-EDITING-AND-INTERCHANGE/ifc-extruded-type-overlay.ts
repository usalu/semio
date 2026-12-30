import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {dirname,resolve} from "node:path";
import {plugin} from "bun";

export const geometry=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/geometry.ts");
export const typePreview=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/type-preview.ts");
const geometryPin="47e7cd4dc575486f93d4a07d1f479c4a2053d6bdf976002ebf9566cb9325f01a",typePin="eeb95bb0d7179de43557d5430c1f19089d16bc0968277b33540932f446f822a2";
const geometryChanges=[
  [
    "import {captureIfcGeometryControl,type IfcGeometryControl} from \"./geometry/control.ts\";",
    "import {captureIfcGeometryControl,type IfcCurveSampling,type IfcGeometryControl} from \"./geometry/control.ts\";"
  ],
  [
    "const geometryItemNames=new Set(",
    "/** 🧰 Evaluate supported swept profiles with the same admission and sampling for placed and type geometry. */\nexport function ifcExtrudedAreaSteps(graph:IfcGeometryGraph,item:IfcEntity,frame:IfcMatrix,scale:number,policy:IfcCurveSampling,maxValues:number):IfcIoSteps<Pick<IfcTriangleMesh,\"positions\"|\"indices\">>{\n  switch(graph.ref(item.args[0]).name){\n    case \"IFCISHAPEPROFILEDEF\": return ifcIProfileExtrusionSteps(graph,item,frame,scale,policy,maxValues);\n    case \"IFCRECTANGLEPROFILEDEF\": return ifcRectangleExtrusionSteps(graph,item,frame,scale,maxValues);\n    case \"IFCCIRCLEPROFILEDEF\": return ifcCircleExtrusionSteps(graph,item,frame,scale,policy,maxValues);\n    case \"IFCROUNDEDRECTANGLEPROFILEDEF\": return ifcRoundedRectangleExtrusionSteps(graph,item,frame,scale,policy,maxValues);\n    default: return ifcPolylineExtrusionSteps(graph,item,frame,scale,policy,maxValues);\n  }\n}\n\nconst geometryItemNames=new Set("
  ],
  [
    "const profile=graph.ref(item.args[0]),steps=profile.name===\"IFCISHAPEPROFILEDEF\"?ifcIProfileExtrusionSteps(graph,item,frame,scale,captured.curveSampling,remainingValues):profile.name===\"IFCRECTANGLEPROFILEDEF\"?ifcRectangleExtrusionSteps(graph,item,frame,scale,remainingValues):profile.name===\"IFCCIRCLEPROFILEDEF\"?ifcCircleExtrusionSteps(graph,item,frame,scale,captured.curveSampling,remainingValues):profile.name===\"IFCROUNDEDRECTANGLEPROFILEDEF\"?ifcRoundedRectangleExtrusionSteps(graph,item,frame,scale,captured.curveSampling,remainingValues):ifcPolylineExtrusionSteps(graph,item,frame,scale,captured.curveSampling,remainingValues),mesh=await runIfcIoSteps(steps,control,\"extrusions\");",
    "const mesh=await runIfcIoSteps(ifcExtrudedAreaSteps(graph,item,frame,scale,captured.curveSampling,remainingValues),control,\"extrusions\");"
  ]
] as const;
const typeChanges=[
  [
    "import {IfcGeometryGraph,ifcAggregate,ifcIdentity,type IfcExchangeOutcome",
    "import {IfcGeometryGraph,ifcAggregate,ifcExtrudedAreaSteps,ifcIdentity,type IfcExchangeOutcome"
  ],
  [
    "/** 🧭️ Resolve type-map face sets in represented local coordinates. */",
    "/** 🧭️ Resolve supported type-map solids and face sets in represented local coordinates. */"
  ],
  [
    "    }else if(item.name===\"IFCTRIANGULATEDFACESET\") {",
    "    }else if(item.name===\"IFCEXTRUDEDAREASOLID\") {\n     mesh=await runIfcIoSteps(ifcExtrudedAreaSteps(graph,item,world,scale,captured.curveSampling,remaining),control,\"type-extrusion\");\n    }else if(item.name===\"IFCTRIANGULATEDFACESET\") {"
  ],
  [
    "message:\"Type preview supports triangulated and polygonal face sets\"",
    "message:\"Type preview supports triangulated and polygonal face sets and extruded area solids\""
  ]
] as const;
function transform(file:string,pin:string,changes:readonly (readonly [string,string])[]):string {
  let source=readFileSync(file,"utf8");
  if(createHash("sha256").update(source).digest("hex")!==pin)throw Error("Extruded type source changed: "+file);
  for(const [a,b] of changes){
    if(source.split(a).length!==2)throw Error("extruded type anchor: "+a.slice(0,100));
    source=source.replace(a,b);
  }
  return source;
}
export function extrudedTypeUpdates():Map<string,string> {
  return new Map([[geometry,transform(geometry,geometryPin,geometryChanges)],[typePreview,transform(typePreview,typePin,typeChanges)]]);
}
export function register():void {
  const sources=extrudedTypeUpdates();
  plugin({name:"extruded-type-preview",setup(build){
    build.onLoad({filter:/(?:geometry|type-preview)[.]ts$/},({path})=>{
      const contents=sources.get(path);
      return contents===undefined?undefined:{contents,loader:"ts",resolveDir:dirname(path)};
    });
  }});
}
