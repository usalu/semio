/** 🕳️ Certifies native inner loop trimming for a bounded planar IFC shell. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {dirname,relative,resolve} from "node:path";
import {concaveFaceUpdates,planar} from "./ifc-r392-concave-face.ts";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";

export {planar};
const app=resolve(dirname(planar),"../../🧪️prototype/app.ts");
const previous="46fbdc16aa041f749c86d39e75a5fd5fa576aafd581f718ba3a010791163629e";
const hash=(text:string)=>createHash("sha256").update(text).digest("hex");
function once(text:string,before:string,after:string){
 assert.equal(text.split(before).length,2,before);
 return text.replace(before,()=>after);
}

/** 🪨 Admits explicit IFC inner bounds without dropping topological boundary edges. */
export async function innerBoundUpdates(){
 let source=await Bun.file(planar).text();
 const updates=hash(source)===previous?new Map<string,string>():await concaveFaceUpdates();
 source=updates.get(planar)??source;
 assert.equal(hash(source),previous);
 const imports='import {validateOwnedIfcPreviewSolidSteps} from "../../../../../../📐️geometry/🧊️boolean/🟦️.ts";';
 source=once(source,imports,imports+'\nimport {triangulateRingsSteps,type RingPoint} from "../../../../../../📐️geometry/🕳️rings/🟦️.ts";\nimport {runIfcIoSteps} from "../control.ts";');
 const shell='  const solid=node(item,"IFCADVANCEDBREP",1),shell=get(solid.args[0],"IFCCLOSEDSHELL",1);';
 source=once(source,shell,`  function readRing(bound:IfcEntity,edgeIds:Set<bigint>){
   const boundSense=boolean(bound.args[1]),loop=get(bound.args[0],"IFCEDGELOOP",1);
   const parts=list(loop.args[0],3,32).map(value=>get(value,"IFCORIENTEDEDGE",4));
   if(!boundSense)parts.reverse();
   const ring:bigint[]=[];
   let closing:bigint|undefined;
   for(const part of parts){
    if(part.args[0]?.kind!=="derived"||part.args[1]?.kind!=="derived")return refuse("edge-owner");
    const shared=edge(part.args[2]),forward=boolean(part.args[3])===boundSense;
    const start=forward?shared.edge.start:shared.edge.end,end=forward?shared.edge.end:shared.edge.start;
    if(edgeIds.has(shared.edge.id)||closing!==undefined&&closing!==start)return refuse("edge-loop");
    edgeIds.add(shared.edge.id);shared.uses.push(forward?1:-1);
    ring.push(start);closing=end;
   }
   if(closing!==ring[0]||new Set(ring).size!==ring.length)return refuse("edge-loop");
   return ring;
  }
`+shell);
 source=once(source,"  let concave=false;","  let concave=false,holeCount=0;\n  const holeWork={remaining:1_048_576};");
 const at=source.indexOf('   const bound=get(list(face.args[0]');
 const end=source.indexOf('   const plane=get(face.args[1]',at);
 assert.ok(at>=0&&end>at);
 source=source.slice(0,at)+`   const bounds=list(face.args[0],1,requireSupportingPlanes?1:8).map(value=>{
    const id=reference(value),entry=entities.get(id);
    if(entry?.name!=="IFCFACEOUTERBOUND"&&entry?.name!=="IFCFACEBOUND")return refuse("face-bound");
    return node(id,entry.name,2);
   });
   const outer=bounds.filter(bound=>bound.name==="IFCFACEOUTERBOUND");
   if(outer.length!==1)return refuse("face-bound");
   const sharedEdges=new Set<bigint>();
   const ring=readRing(outer[0]!,sharedEdges),holes=bounds.filter(bound=>bound.name==="IFCFACEBOUND").map(bound=>readRing(bound,sharedEdges));
   const ids=new Set([...ring,...holes.flat()]);
   if(ids.size!==ring.length+holes.reduce((sum,hole)=>sum+hole.length,0))return refuse("face-bound");
`+source.slice(end);
 source=once(source,"||ring.some(id=>inner(axis,vector(origin,vertexAt(id)))!==0n)","||[...ids].some(id=>inner(axis,vector(origin,vertexAt(id)))!==0n)");
 source=once(source,`   if(remainder<=0n)return refuse("face-winding");
   if(!convex){`,`   if(remainder<=0n)return refuse("face-winding");
   if(holes.length){
    const triangles=await trimInnerBounds([ring,...holes],vertexAt,area,remainder,holeWork,control);
    holeCount+=holes.length;
    faces.set(face.id,{ids,triangles,normal,origin});
    continue;
   }
   if(!convex){`);
 source=once(source,'  if(vertices.size-edges.size+faces.size!==2)return refuse("shell-topology");',
  `  const euler=vertices.size-edges.size+faces.size-holeCount;
  if(holeCount?euler>2||euler%2!==0:euler!==2)return refuse("shell-topology");`);
 source=once(source,"  if(coplanar||reentrant||concave){","  if(coplanar||reentrant||concave||holeCount){");
 source=once(source,"isSingleClosedShell(edges.values(),vertices.size)","isSingleClosedShell(triangles,vertices.size)");
 source=once(source,`function isSingleClosedShell(rows:Iterable<{edge:Edge}>,vertices:number){
 const links=new Map<bigint,bigint[]>();
 for(const {edge:{start,end}} of rows){
  const from=links.get(start)??[],to=links.get(end)??[];
  from.push(end);to.push(start);
  links.set(start,from);links.set(end,to);
 }
 const seen=new Set<bigint>(),first=links.keys().next().value;
 if(first===undefined)return false;
 const pending=[first];
 while(pending.length){
  const vertex=pending.pop()!;
  if(seen.has(vertex))continue;
  seen.add(vertex);
  pending.push(...links.get(vertex)!);
 }
 return seen.size===vertices;
}`,`function isSingleClosedShell(triangles:Point[],vertices:number){
 if(!vertices)return false;
 const links=Array.from({length:vertices},()=>[] as number[]);
 for(const [a,b,c] of triangles){
  links[a]!.push(b,c);
  links[b]!.push(a,c);
  links[c]!.push(a,b);
 }
 const seen=new Set<number>(),pending=[0];
 while(pending.length){
  const vertex=pending.pop()!;
  if(seen.has(vertex))continue;
  seen.add(vertex);
  pending.push(...links[vertex]!);
 }
 return seen.size===vertices;
}`);
 source=once(source,`function simplePlanarRing(ring:readonly bigint[],point:(id:bigint)=>Exact,turn:(a:bigint,b:bigint,c:bigint)=>bigint){
 const opposite=(a:bigint,b:bigint)=>a<0n&&b>0n||a>0n&&b<0n;
 const within=(a:bigint,b:bigint,c:bigint)=>{
  const origin=point(a),axis=vector(origin,point(b)),offset=inner(axis,vector(origin,point(c)));
  return offset>=0n&&offset<=inner(axis,axis);
 };
 for(let i=0;i<ring.length;i++){`,`type ExactPointAt=(id:bigint)=>Exact;
type ExactTurn=(a:bigint,b:bigint,c:bigint)=>bigint;

function planarEdgesMeet(a:bigint,b:bigint,c:bigint,d:bigint,point:ExactPointAt,turn:ExactTurn){
 const opposite=(a:bigint,b:bigint)=>a<0n&&b>0n||a>0n&&b<0n;
 const within=(a:bigint,b:bigint,c:bigint)=>{
  const origin=point(a),axis=vector(origin,point(b)),offset=inner(axis,vector(origin,point(c)));
  return offset>=0n&&offset<=inner(axis,axis);
 };
 const ac=turn(a,b,c),ad=turn(a,b,d),ca=turn(c,d,a),cb=turn(c,d,b);
 return opposite(ac,ad)&&opposite(ca,cb)||ac===0n&&within(a,b,c)||ad===0n&&within(a,b,d)||
  ca===0n&&within(c,d,a)||cb===0n&&within(c,d,b);
}

function simplePlanarRing(ring:readonly bigint[],point:ExactPointAt,turn:ExactTurn){
 for(let i=0;i<ring.length;i++){`);
 source=once(source,`   const ac=turn(a,b,c),ad=turn(a,b,d),ca=turn(c,d,a),cb=turn(c,d,b);
   if(opposite(ac,ad)&&opposite(ca,cb))return false;
   if(ac===0n&&within(a,b,c)||ad===0n&&within(a,b,d)||
      ca===0n&&within(c,d,a)||cb===0n&&within(c,d,b))return false;`,
  "   if(planarEdgesMeet(a,b,c,d,point,turn))return false;");
 source+=`
/** 📐 Proves authored ring direction and area around the bounded shared ring tessellator. */
async function trimInnerBounds(
 rings:readonly bigint[][],point:(id:bigint)=>Exact,turn:(a:bigint,b:bigint,c:bigint)=>bigint,
 outerArea:bigint,work:{remaining:number},control:IfcIoControl,
){
 let expected=outerArea;
 for(const ring of rings.slice(1)){
  let area=0n;
  for(let i=1;i<ring.length-1;i++)area+=turn(ring[0]!,ring[i]!,ring[i+1]!);
  if(area>=0n)return refuse("inner-winding");
  expected+=area;
 }
 if(expected<=0n||rings.some(ring=>!simplePlanarRing(ring,point,turn)))return refuse("face-hole-trim");
 for(const [i,ring] of rings.entries())for(const other of rings.slice(i+1)){
  for(const [j,a] of ring.entries())for(const [k,c] of other.entries()){
   const b=ring[(j+1)%ring.length]!,d=other[(k+1)%other.length]!;
   if(planarEdgesMeet(a,b,c,d,point,turn))return refuse("face-hole-trim");
  }
 }
 const points=rings.flat(),index=new Map(points.map((id,i)=>[id,i]));
 const center=point(points[0]!),vectors=points.map(id=>vector(center,point(id)));
 const scale=Math.max(...vectors.flatMap(value=>value.map(axis=>Math.abs(Number(axis)))));
 if(!(scale>0)||!Number.isFinite(scale))return refuse("coordinate-range");
 const input=vectors.map(value=>value.map(axis=>Number(axis)/scale) as RingPoint);
 const steps=triangulateRingsSteps(input,rings.map(ring=>ring.map(id=>index.get(id)!)));
 const bounded=function*(){
  try{
   for(;;){
    let step;
    try{step=steps.next();}catch{return refuse("face-hole-trim");}
    if(step.done)return step.value;
    if(--work.remaining<0)return refuse("face-hole-budget");
    yield;
   }
  }finally{steps.return([]);}
 };
 const output=await runIfcIoSteps(bounded(),control,"certified-planar-face-holes");
 if(output.length!==points.length+2*(rings.length-1)-2)return refuse("face-hole-trim");
 const triangles:[bigint,bigint,bigint][]=[];
 let covered=0n;
 for(const [a,b,c] of output){
  const triangle:[bigint,bigint,bigint]=[points[a]!,points[b]!,points[c]!],area=turn(...triangle);
  if(area<=0n)return refuse("face-hole-trim");
  covered+=area;
  triangles.push(triangle);
 }
 if(covered!==expected)return refuse("face-hole-trim");
 return triangles;
}
`;
 updates.set(planar,source);
 return updates;
}

if(import.meta.main){
 const updates=await innerBoundUpdates(),root=dirname(app),source=updates.get(planar)!;
 const plan=[{file:relative(process.cwd(),planar),before:previous,after:hash(source),bytes:Buffer.byteLength(source)}];
 await standaloneReleaseCommand({app,html:resolve(root,"index.html"),build:resolve(root,"build.ts"),
  scope:"ifc-standalone-inner-bound-shell-preview",updates,plan,planFile:"ifc-standalone-r393-plan.json"});
}
