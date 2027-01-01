/** 🧪 Checks indexed texture PnIndex against an independent IFC reader. */
import { expect,test } from "bun:test";
import { createRequire } from "node:module";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import {makePnTextureFixture as fixture,pnRows as rows,pnList as list,pnReal as real,pnPixelSamples} from "./ifc-texture-pn-fixture.ts";
import { installPnTextureOverlay } from "./ifc-texture-pn-overlay.ts";
import { assertWebIfcIntegrityV1 } from "./native-source-webifc-integrity.ts";
import vector from "./ifc-texture-pn.json";
import schema from "./ifc-texture-pn.schema.json";
import lock from "./ifc-webifc-oracle-lock.json";

const {decodeIfc4x3IndexedTextureMap,decodeIfc4x3IndexedTextureMapFromGraph}=await installPnTextureOverlay();
const io="../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io";
const {parseIfc4x3Step}=await import(io+"/step.ts");
const {composeIfc4x3Texture}=await import(io+"/texture-compose.ts");
const {extractIfc4x3Triangles,IfcGeometryGraph}=await import(io+"/geometry.ts");
const {prepareTextures}=await import("../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/texture.ts");
test("schema and indexed corner domains",async()=>{
 const Ajv=(await import("ajv/dist/2020")).default;
 expect(new Ajv({strict:false}).validate(schema,vector)).toBe(true);
 const snapshot=await parseIfc4x3Step(await fixture());
 const result=await decodeIfc4x3IndexedTextureMap(snapshot,51n);
 expect(result.artifact?.positionIndices).toEqual(vector.positionIndices);
 expect(result.artifact?.indices.map((i:number)=>result.artifact!.coordinates[i])).toEqual(vector.cornerUV);
 const composition=await composeIfc4x3Texture(snapshot,48n,51n);
 expect(composition.artifact?.positionIndices).toEqual(vector.positionIndices);
 expect(composition.artifact?.cornerUV).toEqual(vector.cornerUV);
 const geometry=await extractIfc4x3Triangles(snapshot);
 const mesh=geometry.artifact?.find((x:{entityId:bigint})=>x.entityId===48n);
 expect(mesh?.indices).toEqual(vector.positionIndices);
 expect(mesh?.normalIndices).toEqual(vector.normalIndices);
});
test("WebIFC independently reads the authored position, normal, and UV domains",async()=>{
 const pkg=resolve(import.meta.dirname,"🗑️generated/web-ifc-proof");
 for(const name of Object.keys(lock.files))assertWebIfcIntegrityV1(name,await readFile(resolve(pkg,name)));
 const {IfcAPI}=createRequire(resolve(pkg,"package.json"))(resolve(pkg,"web-ifc-api-node.js"));
 const api=new IfcAPI();await api.Init();let model:number|undefined;
 try{
  model=api.OpenModel(new TextEncoder().encode(await fixture()));
  expect(api.GetModelSchema(model)).toBe("IFC4X3_ADD2");
  const g=api.GetRawLineData(model,48).arguments,m=api.GetRawLineData(model,51).arguments;
  const coordinates=api.GetRawLineData(model,49).arguments[0],uv=api.GetRawLineData(model,53).arguments[0];
  const n=(v:{value:string|number})=>Number(v.value);
  const raw=g[3].flat().map(n),pn=g[4].map(n);
  expect(raw.map((i:number)=>pn[i-1]-1)).toEqual(vector.positionIndices);
  expect(raw.map((i:number)=>i-1)).toEqual(vector.normalIndices);
  expect(raw.map((i:number)=>g[1][i-1].map(n))).toEqual(vector.normalIndices.map(i=>vector.normals[i]));
  expect(raw.map((i:number)=>coordinates[pn[i-1]-1].map(n))).toEqual(vector.positionIndices.map(i=>vector.points[i]));
  expect(m[3].flat().map((v:{value:number})=>uv[v.value-1].map(n))).toEqual(vector.cornerUV);
 }finally{if(model!==undefined)api.CloseModel(model);api.Dispose();}
});
test("invalid PnIndex domains, grants, and cancellation are refused",async()=>{
 const source=await fixture();
 for(const [from,to] of [
  [list(vector.pn),"(3,1,4,0)"],[list(vector.pn),"(3,1,4,9)"],[list(vector.pn),"(3,1,4)"],
  [rows(vector.triangles),"((2,4),(2,1,3))"],[rows(vector.uvTriangles),"((3,1,4))"],[rows(vector.uvTriangles),"((3,1,9),(2,4,1))"],
  [rows(vector.normals,real),rows(vector.normals.slice(0,3),real)],
 ]){
  const result=await decodeIfc4x3IndexedTextureMap(await parseIfc4x3Step(source.replace(from,to)),51n);
  expect(result.artifact).toBeUndefined();
 }
 const snapshot=await parseIfc4x3Step(source);
 expect((await decodeIfc4x3IndexedTextureMap(snapshot,51n,{maxValues:1})).artifact).toBeUndefined();
 const controller=new AbortController();controller.abort();
 await expect(decodeIfc4x3IndexedTextureMap(snapshot,51n,{signal:controller.signal})).rejects.toBeDefined();
});

test("preview rejects changed mesh ordering and one-sided texture authority",async()=>{
 const source=await fixture(),snapshot=await parseIfc4x3Step(source);
 const geometry=await extractIfc4x3Triangles(snapshot);
 const mesh=geometry.artifact!.find((item:{entityId:bigint})=>item.entityId===48n)!;
 const changed={...mesh,indices:[mesh.indices[1],mesh.indices[0],...mesh.indices.slice(2)]};
 const preview=await prepareTextures(snapshot,[changed],{});
 expect(preview.textures.size).toBe(0);
 expect(preview.findings.map((item:{code:string})=>item.code)).toContain("texture.preview-corners");
 const positive=await parseIfc4x3Step(source.replace(".BOTH.",".POSITIVE."));
 expect((await composeIfc4x3Texture(positive,48n,51n)).artifact).toBeUndefined();
});

test("independent barycentric pixel oracle covers both authored triangles",()=>{
 const colors=[[255,0,0,255],[0,255,0,255],[0,0,255,255],[255,255,0,255]];
 for(let i=0;i<pnPixelSamples.length;i++){
  const [point,expected]=pnPixelSamples[i]!,tri=Math.floor(i/3);
  const positions=vector.positionIndices.slice(tri*3,tri*3+3).map(index=>vector.points[index]!);
  const [a,b,c]=positions,[x,y]=point;
  const determinant=(b![1]!-c![1]!)*(a![0]!-c![0]!)+(c![0]!-b![0]!)*(a![1]!-c![1]!);
  const w0=((b![1]!-c![1]!)*(x-c![0]!)+(c![0]!-b![0]!)*(y-c![1]!))/determinant;
  const w1=((c![1]!-a![1]!)*(x-c![0]!)+(a![0]!-c![0]!)*(y-c![1]!))/determinant;
  const weights=[w0,w1,1-w0-w1],uv=vector.cornerUV.slice(tri*3,tri*3+3);
  expect(weights.every(n=>n>.1)).toBe(true);
  const u=weights.reduce((sum,w,j)=>sum+w*uv[j]![0]!,0),v=weights.reduce((sum,w,j)=>sum+w*uv[j]![1]!,0);
  expect(colors[Math.floor(u*2)+2*Math.floor(v*2)]).toEqual(expected);
 }
});

test("PnIndex cannot fall back to a direct index after graph mutation at a checkpoint",async()=>{
 const graph=(await IfcGeometryGraph.capture(await parseIfc4x3Step(await fixture()))).artifact!;
 const row=graph.lookup(48n)!.args[4];
 if(row?.kind!=="aggregate")throw Error("PnIndex missing");
 let changed=false;
 const result=await decodeIfc4x3IndexedTextureMapFromGraph(graph,51n,{batchSize:1,progress:(event:{phase:string})=>{
  if(event.phase==="texture-position-indices"&&!changed){row.value[1]={kind:"unset"};changed=true;}
 }});
 expect(changed).toBe(true);
 expect(result.artifact?.positionIndices).toEqual(vector.positionIndices);
});

test("PnIndex changes before validation are refused",async()=>{
 const graph=(await IfcGeometryGraph.capture(await parseIfc4x3Step(await fixture()))).artifact!;
 const row=graph.lookup(48n)!.args[4];
 if(row?.kind!=="aggregate")throw Error("PnIndex missing");
 let changed=false;
 const result=await decodeIfc4x3IndexedTextureMapFromGraph(graph,51n,{batchSize:1,progress:(event:{phase:string;completed:number})=>{
  if(event.phase==="texture-pn"&&event.completed===1){row.value[1]={kind:"unset"};changed=true;}
 }});
 expect(changed).toBe(true);
 expect(result.artifact).toBeUndefined();
 expect(result.fidelity).toBe("unsupported");
});
