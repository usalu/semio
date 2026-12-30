import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {dirname,resolve} from "node:path";
import {plugin} from "bun";

export const geometry=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/geometry.ts");
export const typePreview=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/type-preview.ts");
const geometryPin="aba38cffe6356a0664886fe51420e38319ab54f329a59aefe9fd4a101d8ddf42",typePin="1f460e6a2b2f07622a11b3633f5431610ac9d99cfd58ec99bd862550e50085e0";
const geometryChanges=[
  [
    "const geometryItemNames=new Set(",
    "/** 📐 Resolve the single declared project plane angle unit used by revolved solids. */\nexport async function ifcPlaneAngleScale(graph:IfcGeometryGraph,control:IfcIoControl):Promise<number>{\n  const units=await graph.projectUnitsAsync(control),batch=control.batchSize??1024;\n  let angular:IfcEntity|undefined;\n  for(const [index,unit] of units.entries()){\n    if(index%batch===0)await ifcCheckpoint(control,\"revolution-units\",index,units.length);\n    if(!ifcIsSubtype(unit.name,\"IFCNAMEDUNIT\")||unit.args[1]?.kind!==\"enum\"||unit.args[1].value!==\"PLANEANGLEUNIT\")continue;\n    if(angular)throw new IfcStepError(\"geometry.units\",\"Exactly one declared project plane angle unit is required\");\n    angular=unit;\n  }\n  if(!angular)throw new IfcStepError(\"geometry.units\",\"Exactly one declared project plane angle unit is required\");\n  return (await graph.unitMeasureAsync(angular,control)).scale;\n}\n\nconst geometryItemNames=new Set("
  ],
  [
    "  let scale:number;\n  try {scale=await graph.lengthScaleAsync(control);",
    "  let scale:number,angleScale:number|undefined;\n  try {scale=await graph.lengthScaleAsync(control);"
  ],
  [
    "const units=await graph.projectUnitsAsync(control);let angular:IfcEntity|undefined;for(let unitIndex=0;unitIndex<units.length;unitIndex++){if(unitIndex % control.batchSize! === 0)await ifcCheckpoint(control,\"revolution-units\",unitIndex,units.length);const unit=units[unitIndex]!;if(ifcIsSubtype(unit.name,\"IFCNAMEDUNIT\")&&unit.args[1]?.kind===\"enum\"&&unit.args[1].value===\"PLANEANGLEUNIT\"){if(angular)throw new IfcStepError(\"geometry.units\",\"Exactly one declared project plane angle unit is required\");angular=unit;}}if(!angular)throw new IfcStepError(\"geometry.units\",\"Exactly one declared project plane angle unit is required\");const angleScale=(await graph.unitMeasureAsync(angular,control)).scale,mesh=await runIfcIoSteps",
    "angleScale??=await ifcPlaneAngleScale(graph,control);const mesh=await runIfcIoSteps"
  ]
] as const;
const typeChanges=[
  [
    "ifcExtrudedAreaSteps,ifcIdentity,type IfcExchangeOutcome",
    "ifcExtrudedAreaSteps,ifcIdentity,ifcPlaneAngleScale,type IfcExchangeOutcome"
  ],
  [
    "import {ifcPolygonalFaceSetSteps} from \"./geometry/polygonal.ts\";",
    "import {ifcPolygonalFaceSetSteps} from \"./geometry/polygonal.ts\";\nimport {ifcRevolvedAreaSteps} from \"./geometry/revolve.ts\";"
  ],
  [
    "let remaining=control.maxValues!;",
    "let remaining=control.maxValues!,angleScale:number|undefined;"
  ],
  [
    "    }else if(item.name===\"IFCTRIANGULATEDFACESET\") {",
    "    }else if(item.name===\"IFCREVOLVEDAREASOLID\") {\n     angleScale??=await ifcPlaneAngleScale(graph,control);\n     mesh=await runIfcIoSteps(ifcRevolvedAreaSteps(graph,item,world,scale,angleScale,captured.curveSampling,remaining),control,\"type-revolution\");\n    }else if(item.name===\"IFCTRIANGULATEDFACESET\") {"
  ],
  [
    "message:\"Type preview supports triangulated and polygonal face sets and extruded area solids\"",
    "message:\"Type preview supports triangulated and polygonal face sets, extruded area solids and revolved area solids\""
  ]
] as const;
function transform(file:string,pin:string,changes:readonly (readonly [string,string])[]):string {
  let source=readFileSync(file,"utf8");
  if(createHash("sha256").update(source).digest("hex")!==pin)throw Error("Revolved type source changed: "+file);
  for(const [a,b] of changes){
    if(source.split(a).length!==2)throw Error("revolved type anchor: "+a.slice(0,100));
    source=source.replace(a,b);
  }
  return source;
}
export function revolvedTypeUpdates():Map<string,string> {
  return new Map([[geometry,transform(geometry,geometryPin,geometryChanges)],[typePreview,transform(typePreview,typePin,typeChanges)]]);
}
export function register():void {
  const sources=revolvedTypeUpdates();
  plugin({name:"revolved-type-preview",setup(build){
    build.onLoad({filter:/(?:geometry|type-preview)[.]ts$/},({path})=>{
      const contents=sources.get(path);
      return contents===undefined?undefined:{contents,loader:"ts",resolveDir:dirname(path)};
    });
  }});
}
