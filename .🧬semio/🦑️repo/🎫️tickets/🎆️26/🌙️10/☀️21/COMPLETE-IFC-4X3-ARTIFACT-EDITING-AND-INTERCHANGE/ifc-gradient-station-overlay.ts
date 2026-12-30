/** 🎛️ Composes the shared gradient-frame proof and native station authoring guard. */
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import {root} from "./ifc-straight-sectioned-solid-fixture.ts";

function once(source:string,before:string,after:string):string {
  const pos=source.indexOf(before);
  if(pos<0||source.indexOf(before,pos+before.length)>=0)throw Error("Gradient station anchor changed: "+before.slice(0,100));
  return source.slice(0,pos)+after+source.slice(pos+before.length);
}

export function gradientStationUpdates():Map<string,string> {
  const mesh=resolve(root,"🚪️io/geometry/sectioned-solid.ts");
  const owner=resolve(root,"🧪️prototype/section-station-edit.ts");
  let shape=readFileSync(mesh,"utf8");
  shape=once(shape,'function* curvedSections(graph:IfcGeometryGraph,item:IfcEntity,directrix:IfcEntity,representation:IfcEntity|undefined,world:IfcMatrix,scale:number,policy:IfcCurveSampling,limit:number):IfcIoSteps<Pick<IfcTriangleMesh,"positions"|"indices">> {',
    'function* gradientFrameSteps(graph:IfcGeometryGraph,item:IfcEntity,directrix:IfcEntity,representation:IfcEntity|undefined,world:IfcMatrix,scale:number,policy:IfcCurveSampling,limit:number) {');
  shape=once(shape,
    `  const first=station(graph,placements[0]!,directrix),last=station(graph,placements[1]!,directrix),span=last-first;
  if(first<0||last>path.length||!(span>0))refuse("Gradient section stations must increase within the native curve length");
  const curvature=path.curvatureBound;
  if(!Number.isFinite(radius)||radius*curvature>0.25||span*curvature>Math.PI/3)
    refuse("The gradient section bend exceeds the represented profile envelope");`,
    `  if(!Number.isFinite(radius)||radius*path.curvatureBound>0.25)
    refuse("The gradient section bend exceeds the represented profile envelope");
  return {path,points,tolerance,placements};
}

/** 🛣️ Reads the same certified distance domain used by the native gradient frame preview. */
export function* ifcGradientSectionRangeSteps(graph:IfcGeometryGraph,item:IfcEntity,directrix:IfcEntity,representation:IfcEntity,world:IfcMatrix,scale:number,policy:IfcCurveSampling,limit:number):IfcIoSteps<{length:number;curvature:number}> {
  const {path}=yield* gradientFrameSteps(graph,item,directrix,representation,world,scale,policy,limit);
  return {length:path.length,curvature:path.curvatureBound};
}

function* curvedSections(graph:IfcGeometryGraph,item:IfcEntity,directrix:IfcEntity,representation:IfcEntity|undefined,world:IfcMatrix,scale:number,policy:IfcCurveSampling,limit:number):IfcIoSteps<Pick<IfcTriangleMesh,"positions"|"indices">> {
  const {path,points,tolerance,placements}=yield* gradientFrameSteps(graph,item,directrix,representation,world,scale,policy,limit);
  const first=station(graph,placements[0]!,directrix),last=station(graph,placements[1]!,directrix),span=last-first;
  if(first<0||last>path.length||!(span>0))refuse("Gradient section stations must increase within the native curve length");
  const curvature=path.curvatureBound;
  if(span*curvature>Math.PI/3)refuse("The gradient section bend exceeds the represented profile envelope");`);
  let station=readFileSync(owner,"utf8");
  station=once(station,"/** 📌 Proves a straight native section station is owned by the selected occurrence. */","/** 📌 Proves native section stations are owned by the selected occurrence and fit the represented directrix. */");
  station=once(station,
    'import {declaredField,entityValues} from "./model-fields.ts";',
    `import {declaredField,entityValues} from "./model-fields.ts";
import {IfcGeometryGraph,ifcMultiply} from "../🚪️io/geometry.ts";
import {captureIfcGeometryControl} from "../🚪️io/geometry/control.ts";
import {ifcGradientSectionRangeSteps} from "../🚪️io/geometry/sectioned-solid.ts";
import {captureIfcIoControlScope,IfcStepError,runIfcIoSteps} from "../🚪️io/control.ts";`);
  station=once(station,"  readonly length:number;","  readonly length:number;\n  readonly curvature?:number;");
  station=once(station,
    `function validRange(length:number,start:number,end:number):boolean {
  return Number.isFinite(start)&&Number.isFinite(end)&&start>=0&&start<end&&end<=length;
}`,
    `function validRange(length:number,start:number,end:number):boolean {
  return Number.isFinite(start)&&Number.isFinite(end)&&start>=0&&start<end&&end<=length;
}

async function gradientRange(snapshot:IfcSnapshot,product:IfcEntity,representation:IfcEntity,item:IfcEntity,directrix:IfcEntity,control:IfcIoControl) {
  const captured=captureIfcGeometryControl(control),scope=captureIfcIoControlScope(captured);
  return scope.run(async()=>{
    try{
      const graph=(await IfcGeometryGraph.capture(snapshot,scope.control)).artifact;
      if(!graph)return;
      const represented=graph.ref(representation.args[0]);
      const context=represented.name==="IFCGEOMETRICREPRESENTATIONSUBCONTEXT"?graph.ref(represented.args[6]):represented;
      const placement=await graph.placementAsync(field(product,"OBJECTPLACEMENT"),scope.control);
      const frame=ifcMultiply(graph.axis(context.args[4]),placement);
      const scale=await graph.lengthScaleAsync(scope.control);
      return await runIfcIoSteps(ifcGradientSectionRangeSteps(graph,item,directrix,representation,frame,scale,captured.curveSampling,scope.control.maxValues!),scope.control,"section-station-curve");
    }catch(error){
      scope.rethrowCallerFailure();
      if(!(error instanceof IfcStepError)||error.code==="io.cancelled")throw error;
    }
  });
}`);
  const start='  const directrix=direct(field(item,"DIRECTRIX"),"IFCPOLYLINE");';
  const end='  const profiles=aggregate(field(item,"CROSSSECTIONS"))';
  const from=station.indexOf(start),to=station.indexOf(end,from);
  if(from<0||to<from)throw Error("Gradient section directrix anchor changed");
  station=station.slice(0,from)+`  const directrixField=field(item,"DIRECTRIX");
  const directrix=direct(directrixField,"IFCPOLYLINE")??direct(directrixField,"IFCGRADIENTCURVE");
  if(!directrix)return;
  let length:number|undefined,curvature:number|undefined;
  if(directrix.name==="IFCPOLYLINE"){
`+station.slice(from+start.length,to).split("\n").filter(line=>line.trim()&&line.trim()!=="if(!directrix)return;").map(line=>"  "+line.trimEnd().replace("const length=Math.hypot","length=Math.hypot")).join("\n")+`\n  }
`+station.slice(to);
  station=once(station,'  if(!start||!end||!validRange(length,start.value,end.value))return;','  if(!start||!end)return;');
  station=once(station,
    '  return {product:productId,item:itemId,directrix:directrix.id,length,stations:[start,end]};',
    `  if(length===undefined){
    const range=await gradientRange(snapshot,product,representation,item,directrix,control);
    if(!range)return;
    ({length,curvature}=range);
  }
  const proof:IfcSectionStationEdit={product:productId,item:itemId,directrix:directrix.id,length,curvature,stations:[start,end]};
  return sectionStationIssue(proof,[start.value,end.value])?undefined:proof;`);
  station=once(station,
    '/** 🔁 Builds a single reversible native command that changes only the two distance slots. */\nexport function sectionStationDiff(proof:IfcSectionStationEdit,values:readonly number[]):IfcDiff {',
    `/** 📏 Returns the first native range or curvature constraint violated by a proposed interval. */
export function sectionStationIssue(proof:IfcSectionStationEdit,values:readonly number[]):"section.station-range"|"section.station-span"|undefined {
  const [start,end]=values;
  if(values.length!==2||start===undefined||end===undefined||!validRange(proof.length,start,end))
    return "section.station-range";
  if((end-start)*(proof.curvature??0)>Math.PI/3)return "section.station-span";
}

/** 🔁 Builds a single reversible native command that changes only the two distance slots. */
export function sectionStationDiff(proof:IfcSectionStationEdit,values:readonly number[]):IfcDiff {`);
  station=once(station,
    `  const [start,end]=values;
  if(values.length!==2||start===undefined||end===undefined||!validRange(proof.length,start,end))
    throw Error("section.station-range");`,
    '  const issue=sectionStationIssue(proof,values);\n  if(issue)throw Error(issue);');
  const app=resolve(root,"🧪️prototype/app.ts");
  let ui=readFileSync(app,"utf8");
  ui=once(ui,"import {inspectSectionStationEdit,sectionStationDiff,type IfcSectionStationEdit}",
    "import {inspectSectionStationEdit,sectionStationDiff,sectionStationIssue,type IfcSectionStationEdit}");
  ui=once(ui,"station.length!==priorStation.length||","station.length!==priorStation.length||station.curvature!==priorStation.curvature||");
  ui=once(ui,"fresh.length!==target.length||","fresh.length!==target.length||fresh.curvature!==target.curvature||");
  ui=once(ui,
    ` if(!Number.isFinite(values[0])||!Number.isFinite(values[1])||values[0]<0||values[0]>=values[1]||values[1]>target.length){stationEnd.setCustomValidity(locale==="de"?"Beginn und Ende müssen innerhalb der Achse aufsteigend sein.":"Start and end must increase within the axis.");stationEnd.reportValidity();return;}`,
    ` const issue=sectionStationIssue(target,values);
 if(issue){
  stationEnd.setCustomValidity(issue==="section.station-span"
    ? (locale==="de"?"Der Abstand ist für die Krümmung der Achse zu groß.":"The station interval is too long for the axis curvature.")
    : (locale==="de"?"Beginn und Ende müssen innerhalb der Achse aufsteigend sein.":"Start and end must increase within the axis."));
  stationEnd.reportValidity();return;
 }`);
  return new Map([[mesh,shape],[owner,station],[app,ui]]);
}
