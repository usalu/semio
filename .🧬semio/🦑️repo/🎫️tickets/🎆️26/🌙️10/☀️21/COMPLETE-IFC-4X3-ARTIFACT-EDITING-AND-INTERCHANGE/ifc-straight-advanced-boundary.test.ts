/** 🧱 Exercises authored 3D IFC advanced boundaries without fabricating a lower edge lift. */
import {expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {resolve} from "node:path";
import Ajv from "ajv";
import {Vector3} from "three";
import {ifcNumber,parseIfc4x3Step} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/step.ts";
import type {IfcEntity,IfcValue} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🟦️.ts";
import {readIfcStraightEdge3d,readIfcStraightAdvancedBoundary} from "./ifc-straight-advanced-boundary.ts";
import vector from "./ifc-straight-advanced-boundary-cases.json";
import schema from "./ifc-straight-advanced-boundary-cases.schema.json";

const source=await Bun.file(resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️fixtures/official/cube-advanced-brep.ifc")).text();
const graph=new Map((await parseIfc4x3Step(source)).entities.map(entity=>[entity.id,entity]));
const get=(id:bigint)=>graph.get(id);
const unsafeGet=(id:bigint)=>graph.get(id)!;
const pointed=(arg:IfcValue|undefined)=>{
  if(arg?.kind!=="reference")throw Error("Expected reference");
  return unsafeGet(arg.value);
};
function referencePoint(vertex:bigint):Vector3{
  const coordinates=pointed(unsafeGet(vertex).args[0]).args[0];
  if(coordinates?.kind!=="aggregate")throw Error("Expected coordinates");
  const [x,y,z]=coordinates.value.map(ifcNumber);
  return new Vector3(x,y,z);
}
function change(entity:IfcEntity,index:number,value:IfcValue):IfcEntity {
  return {...entity,args:entity.args.map((arg,i)=>i===index?value:arg)};
}

test("actual 3D straight curves match their authored vertices, while 2D lower curves refuse",()=>{
  expect(new Ajv({strict:true}).validate(schema,vector)).toBe(true);
  expect(createHash("sha256").update(source).digest("hex")).toBe(vector.source);
  for(const [id,curve,valid] of vector.edges){
    const read=()=>readIfcStraightEdge3d(get,BigInt(id));
    if(!valid){expect(read).toThrow("ifc.brep.edge-dimension");continue;}
    const edge=read();
    expect(edge.curveId).toBe(BigInt(curve));
    expect(new Vector3(...edge.start).distanceTo(referencePoint(edge.startId))).toBe(0);
    expect(new Vector3(...edge.end).distanceTo(referencePoint(edge.endId))).toBe(0);
    expect(new Vector3(...edge.start).distanceTo(new Vector3(...edge.end))).toBeGreaterThan(0);
  }
});

test("one explicit cap closes by vertex identity and reversed orientation uses the same authored edges",()=>{
  for(const faceId of vector.ambiguousFaces)expect(()=>readIfcStraightAdvancedBoundary(get,BigInt(faceId))).toThrow("ifc.brep.edge-dimension");
  const {face,surface,order}=vector.admittedFace;
  const boundary=readIfcStraightAdvancedBoundary(get,BigInt(face));
  expect(boundary.surfaceId).toBe(BigInt(surface));
  expect(boundary.edges.map(edge=>Number(edge.id))).toEqual(order);
  const links=boundary.edges.map(edge=>[edge.startId,edge.endId]);
  expect(links.every((link,index)=>link[1]===links[(index+1)%links.length]![0])).toBe(true);
  const reversed=readIfcStraightAdvancedBoundary(id=>id===110n?change(unsafeGet(id),1,{kind:"enum",value:"F"}):get(id),BigInt(face));
  expect(reversed.edges.map(edge=>[edge.startId,edge.endId])).toEqual(links.toReversed().map(([start,end])=>[end,start]));
  expect(reversed.sameSense).toBe(boundary.sameSense);
});

test("edge sense is checked against the declared polyline and wrong loop connections refuse",()=>{
  const edge=change(unsafeGet(65n),3,{kind:"enum",value:"F"});
  expect(()=>readIfcStraightEdge3d(id=>id===65n?edge:get(id),65n)).toThrow("ifc.brep.edge-endpoint");
  const line=unsafeGet(64n),points=line.args[0];
  if(points?.kind!=="aggregate")throw Error("Expected two points");
  const flipped=change(line,0,{kind:"aggregate",value:points.value.toReversed()});
  const admitted=readIfcStraightEdge3d(id=>id===65n?edge:id===64n?flipped:get(id),65n);
  expect(admitted).toEqual(readIfcStraightEdge3d(get,65n));
  const disconnected=change(unsafeGet(107n),2,{kind:"reference",value:81n});
  expect(()=>readIfcStraightAdvancedBoundary(id=>id===107n?disconnected:get(id),115n)).toThrow("ifc.brep.loop-continuity");
});
