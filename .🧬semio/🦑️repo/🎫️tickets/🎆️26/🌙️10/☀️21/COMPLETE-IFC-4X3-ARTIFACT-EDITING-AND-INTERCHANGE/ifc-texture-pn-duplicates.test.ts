/** 🧬 Checks duplicated point targets with distinct authored normal indices. */
import {expect,test} from "bun:test";
import {createRequire} from "node:module";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
import {installPnTextureOverlay} from "./ifc-texture-pn-overlay.ts";
import {makePnTextureFixture,pnList,pnRows,pnReal} from "./ifc-texture-pn-fixture.ts";
import {assertWebIfcIntegrityV1} from "./native-source-webifc-integrity.ts";
import vector from "./ifc-texture-pn.json";
import lock from "./ifc-webifc-oracle-lock.json";

const {decodeIfc4x3IndexedTextureMap}=await installPnTextureOverlay();
const io="../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io";
const {parseIfc4x3Step}=await import(io+"/step.ts");
const {extractIfc4x3Triangles}=await import(io+"/geometry.ts");

test("duplicate PnIndex target preserves distinct raw normal and UV corner domains",async()=>{
 let source=await makePnTextureFixture();
 const swap=(from:string,to:string)=>{expect(source.split(from)).toHaveLength(2);source=source.replace(from,to);};
 swap(pnList(vector.pn),pnList([...vector.pn,1]));
 swap(pnRows(vector.triangles),pnRows([[2,4,1],[5,1,3]]));
 swap(pnRows(vector.normals,pnReal),pnRows([...vector.normals,[.3,0,.95]],pnReal));
 const snapshot=await parseIfc4x3Step(source);
 const uv=(await decodeIfc4x3IndexedTextureMap(snapshot,51n)).artifact!;
 expect(uv.positionIndices).toEqual(vector.positionIndices);
 expect(uv.indices.map((i:number)=>uv.coordinates[i])).toEqual(vector.cornerUV);
 const mesh=(await extractIfc4x3Triangles(snapshot)).artifact!.find((item:{entityId:bigint})=>item.entityId===48n)!;
 expect(mesh.indices).toEqual(vector.positionIndices);
 expect(mesh.normalIndices).toEqual([1,3,0,4,0,2]);
 const pkg=resolve(import.meta.dirname,"🗑️generated/web-ifc-proof");
 for(const name of Object.keys(lock.files))assertWebIfcIntegrityV1(name,await readFile(resolve(pkg,name)));
 const {IfcAPI}=createRequire(resolve(pkg,"package.json"))(resolve(pkg,"web-ifc-api-node.js"));
 const api=new IfcAPI();await api.Init();let model:number|undefined;
 try{
  model=api.OpenModel(new TextEncoder().encode(source));
  const g=api.GetRawLineData(model,48).arguments,m=api.GetRawLineData(model,51).arguments;
  const uvs=api.GetRawLineData(model,53).arguments[0];
  const n=(v:{value:string|number})=>Number(v.value),raw=g[3].flat().map(n),pn=g[4].map(n);
  expect(raw.map((i:number)=>pn[i-1]-1)).toEqual(mesh.indices);
  expect(raw.map((i:number)=>i-1)).toEqual(mesh.normalIndices);
  expect(raw.map((i:number)=>g[1][i-1].map(n))).toEqual(raw.map((i:number)=>[...vector.normals,[.3,0,.95]][i-1]));
  expect(m[3].flat().map((v:{value:number})=>uvs[v.value-1].map(n))).toEqual(vector.cornerUV);
 }finally{if(model!==undefined)api.CloseModel(model);api.Dispose();}
});
