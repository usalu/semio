import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {dirname,resolve} from "node:path";
import {plugin} from "bun";
export const axisFile=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/axis-preview.ts");
export const preimage="0348e8c1a640a58f5beb0b9a8aee38b99017a7bd3eb47df5978fb057a76d7d7c";
function replace(s:string,a:string,b:string){if(s.split(a).length!==2)throw Error("axis circle anchor: "+a.slice(0,100));return s.replace(a,b)}
export function axisCircle(s:string){
s=replace(s,'import {IfcGeometryGraph,ifcAggregate,ifcMultiply,ifcTransform}', 'import {IfcGeometryGraph,ifcAggregate,ifcMultiply,ifcTransform,ifcPlaneAngleScale}');
s=replace(s,'import {ifcGeometryVectorSteps}',`import {ifcNumber} from "../🚪️io/step.ts";
import type {IfcEntity} from "../🧬️schema/📸️snapshot/🟦️.ts";
import type {IfcMatrix,IfcCurveSampling} from "../🚪️io/geometry.ts";
import type {IfcIoControl} from "../🚪️io/control.ts";
import {captureIfcGeometryControl,ifcCircleSegments} from "../🚪️io/geometry/control.ts";
import {ifcGeometryVectorSteps}`);
s=replace(s,' const scope=captureIfcIoControlScope(source),control=scope.control;', ' const captured=captureIfcGeometryControl(source),scope=captureIfcIoControlScope(captured),control=scope.control;');
s=replace(s,'     const item=graph.ref(iv);if(item.name!=="IFCPOLYLINE"||item.complex?.length||item.args.length!==1){unsupported.push(item.id);continue}',`     const item=graph.ref(iv);
     if(item.name==="IFCTRIMMEDCURVE"){
      const arc=await circularAxis(graph,item,parent,frame,scale,captured.curveSampling,control,lines.length);
      if(!arc){unsupported.push(item.id);continue}
      for(const points of arc)lines.push({productId:p.id,representationId:rep.id,itemId:item.id,points});
      continue;
     }
     if(item.name!=="IFCPOLYLINE"||item.complex?.length||item.args.length!==1){unsupported.push(item.id);continue}`);
s+=`
async function circularAxis(graph:IfcGeometryGraph,item:IfcEntity,parent:IfcEntity,world:IfcMatrix,scale:number,policy:IfcCurveSampling,control:IfcIoControl,previous:number):Promise<[Point,Point][]|undefined>{
 const sense=item.args[3],master=item.args[4];
 if(item.complex?.length||item.args.length!==5||sense?.kind!=="enum"||sense.value!=="T"||master?.kind!=="enum"||!["PARAMETER","CARTESIAN"].includes(master.value))return;
 const circle=graph.ref(item.args[0]);if(circle.name!=="IFCCIRCLE"||circle.complex?.length||circle.args.length!==2||graph.ref(circle.args[0]).name!=="IFCAXIS2PLACEMENT3D")return;
 const radiusValue=circle.args[1],precisionValue=parent.args[3];
 if(!radiusValue||(radiusValue.kind!=="real"&&radiusValue.kind!=="integer")||!precisionValue||precisionValue.kind!=="real")return;
 const radius=ifcNumber(radiusValue),precision=ifcNumber(precisionValue);if(!(radius>0)||!Number.isFinite(radius*scale)||!(precision>0)||!Number.isFinite(precision)||precision>radius*.001)return;
 const angleScale=await ifcPlaneAngleScale(graph,control);if(!(angleScale>0)||!Number.isFinite(angleScale))return;
 const localFrame=graph.axis(circle.args[0]),absoluteFrame=ifcMultiply(world,localFrame),angles:number[]=[];
 for(const raw of [item.args[1],item.args[2]]){
  if(raw?.kind!=="aggregate"||raw.value.length!==2)return;
  const param=raw.value.find(x=>x.kind==="typedValue"&&x.value.name==="IFCPARAMETERVALUE"&&x.value.items.length===1),point=raw.value.find(x=>x.kind==="reference");
  if(!param||param.kind!=="typedValue"||!point||point.kind!=="reference")return;
  const scalar=param.value.items[0];if(!scalar||(scalar.kind!=="real"&&scalar.kind!=="integer"))return;
  const theta=ifcNumber(scalar)*angleScale;if(!Number.isFinite(theta)||theta<0||theta>2*Math.PI)return;
  const expected=ifcTransform(localFrame,[radius*Math.cos(theta),radius*Math.sin(theta),0]);
  const actual=await runIfcIoSteps(ifcGeometryVectorSteps(graph,point,"IFCCARTESIANPOINT",3),control,"axis-circle-trims");
  if(actual.some(n=>!Number.isFinite(n))||Math.hypot(...actual.map((n,i)=>n-expected[i]!))>precision)return;
  const offset=actual.map((n,i)=>n-localFrame[12+i]!);
  const u=offset.reduce((sum,n,i)=>sum+n*localFrame[i]!,0),v=offset.reduce((sum,n,i)=>sum+n*localFrame[4+i]!,0);
  const cartesian=Math.atan2(v,u),unwrapped=cartesian+2*Math.PI*Math.round((theta-cartesian)/(2*Math.PI));
  if(!Number.isFinite(unwrapped))return;
  angles.push(master.value==="CARTESIAN"?unwrapped:theta);
 }
 const span=angles[1]!-angles[0]!;if(!(span>0&&span<2*Math.PI))return;
 const metres=radius*scale,tolerance=Math.max(policy.absoluteChordErrorMetres,policy.relativeChordError*metres);
 const magnitude=Math.max(metres,1,...[world,localFrame,absoluteFrame].flatMap(m=>[12,13,14].map(i=>Math.abs(m[i]!*scale))));
 if(!Number.isFinite(magnitude)||!(metres>=2**-1022)||!Number.isFinite(tolerance)||magnitude*64*Number.EPSILON>tolerance/4)return;
 const stricter={...policy,absoluteChordErrorMetres:policy.absoluteChordErrorMetres/2,relativeChordError:policy.relativeChordError/2};
 const full=ifcCircleSegments(metres,stricter),count=Math.max(1,Math.ceil(full*span/(2*Math.PI)));
 if((previous+count)*6>control.maxValues!)throw Error("Axis value grant exhausted");
 const segments:[Point,Point][]=[],convert=(theta:number)=>ifcTransform(absoluteFrame,[radius*Math.cos(theta),radius*Math.sin(theta),0]).map(n=>n*scale) as Point;
 let start=convert(angles[0]!);if(start.some(n=>!Number.isFinite(n)))throw Error("Nonfinite axis point");
 for(let i=1;i<=count;i++){if(i%(control.batchSize!)===0)await ifcCheckpoint(control,"axis-circle",i,count);const end=convert(angles[0]!+span*i/count);if(end.some(n=>!Number.isFinite(n))||start.every((n,j)=>n===end[j]))throw Error("Collapsed axis arc");segments.push([start,end]);start=end}
 return segments;
}

`;
return s;
}
export function register(){const source=readFileSync(axisFile,"utf8");if(createHash("sha256").update(source).digest("hex")!==preimage)throw Error("axis preimage changed");const contents=axisCircle(source);plugin({name:"axis-circle",setup(build){const filter=new RegExp("^"+axisFile.replace(/[.*+?^${}()|[\]\\]/g,"\\$&")+"$");build.onLoad({filter},()=>({contents,loader:"ts",resolveDir:dirname(axisFile)}));}})}
